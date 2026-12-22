//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The three rules that end an up leg early**, without stopping the motor (protocol.md, "The
//! range rule"): a dwell in progress finishes, a ramp stops, the last point dwelled becomes the
//! sweep's top and the down leg goes on from it, after the normal turn's coast and zero, which
//! the zero line needs -- unless the setup asks for no zero at the turn (`top_turn_zero=no`),
//! when the down leg goes on from it straight away.
//!
//! | Rule | Turns the up leg when | Flag; event |
//! |---|---|---|
//! | the range rule | the cell's net load, \|thrust − `moving_mass_g`\|, passes `range_percent` of `cell_rating_g` in two samples running: 90 g of thrust plus the moving mass with the defaults | `in_range`; `range` |
//! | the power rule | a dwell's mean power, the INA226's V × I, passes the soft limit: `power_soft_percent` of `charger_current_ma` × the dwell's mean voltage, capped at 90 % of `power_hard_limit_w` | `near_power`; `power` |
//! | two unsettled points | two points in a row unsettled, as at the throttle ceiling | `unsettled` |
//!
//! **The soft limit at each setting**, for the default 75 % and 3,000 mA (protocol.md, "The
//! supply"): 11.25 W at 5 V, 20.25 at 9, 27 at 12, 33.75 at 15, and 36 W at 20 V, where 45 W is
//! capped at 90 % of 40 W.
//!
//! Without the cell's calibration (`moving_mass_g` not set) the range rule cannot act.
//!
//! **"Passes" is strictly over**: a net load of exactly 90 g, or a dwell's power exactly on the
//! soft limit, turns nothing. **A leg turns once**: the first rule to fire turns it, and none
//! answers again until [`Turning::new_leg`], so the sequence hears one reason, one flag and one
//! event per leg. The rules are the up leg's: the sequence asks them on the up leg only, and
//! calls `new_leg` as each leg begins.

use crate::types::{EventKind, Flag, Means, RunParameters};

/// The range rule fires on this many thrust samples running.
pub const RANGE_SAMPLES: u32 = 2;

/// The soft limit is capped at this share of `power_hard_limit_w`.
pub const SOFT_CAP_SHARE: f64 = 0.9;

/// Unsettled points in a row that turn the leg.
pub const UNSETTLED_IN_A_ROW: u32 = 2;

/// **Which rule turned the leg.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnReason {
    Range,
    Power,
    Unsettled,
}

impl TurnReason {
    /// The flag it puts on the point's row and the sweep: `in_range`, `near_power`, `unsettled`.
    pub fn flag(self) -> Flag {
        match self {
            TurnReason::Range => Flag::InRange,
            TurnReason::Power => Flag::NearPower,
            TurnReason::Unsettled => Flag::Unsettled,
        }
    }

    /// Its `event` line's kind: `range` or `power`; `None` for two unsettled points, which have
    /// none in protocol.md.
    pub fn event_kind(self) -> Option<EventKind> {
        match self {
            TurnReason::Range => Some(EventKind::Range),
            TurnReason::Power => Some(EventKind::Power),
            TurnReason::Unsettled => None,
        }
    }
}

/// **The soft limit, in W**, at a mean voltage of `voltage_v`.
///
/// The charger's power is its current -- `charger_current_ma`, from its label at the setting the
/// voltage at rest is near -- times the voltage the dwell measured, not a setting's nominal one
/// (protocol.md, "The range rule"): a charger that sags under load has less to give. The cap
/// keeps the soft limit under the hard one, so that the climb turns before `power_high` would
/// stop the motor.
pub fn soft_limit_w(parameters: &RunParameters, voltage_v: f64) -> f64 {
    // The parameters are `f32`s, each widened to `f64` exactly: the rule itself is the one below.
    soft_limit_w_f64(
        parameters.charger_current_ma as f64,
        parameters.power_soft_percent as f64,
        parameters.power_hard_limit_w as f64,
        voltage_v,
    )
}

/// **The soft limit, in W, from `f64` numbers**: the rule of [`soft_limit_w`] as config.json's
/// text gives each parameter, the form the host analyzer's head follows, where the run's rule takes
/// the firmware's `f32` parameters. One formula: the charger's power at the
/// voltage, `power_soft_percent` of it, capped at [`SOFT_CAP_SHARE`] of `power_hard_limit_w`, in
/// that order, so that the two forms differ only by the `f32` rounding of their inputs.
pub fn soft_limit_w_f64(
    charger_current_ma: f64,
    power_soft_percent: f64,
    power_hard_limit_w: f64,
    voltage_v: f64,
) -> f64 {
    let charger_power_w = charger_current_ma * voltage_v / 1000.0;
    let soft_w = power_soft_percent * charger_power_w / 100.0;
    let cap_w = SOFT_CAP_SHARE * power_hard_limit_w;
    if soft_w > cap_w {
        cap_w
    } else {
        soft_w
    }
}

/// **The cell's net load**, in g, on the safe side both ways (protocol.md, "The range rule"). The
/// thrust is reckoned from a zero taken with the motor and the propeller resting on the cell, so
/// the cell carries their weights less the thrust. Lifting, the pull is the thrust less the moving
/// mass, the propeller's weight left out, which can only make it larger; pushing, the press is the
/// moving mass and the propeller's weight with the push, the weight counted, as leaving it out
/// would make it smaller. The larger of the two is the load.
pub fn net_load_g(thrust_g: f64, moving_mass_g: f32, propeller_g: f64) -> f64 {
    let moving_mass_g = moving_mass_g as f64;
    let pulling_g = thrust_g - moving_mass_g;
    let pressing_g = moving_mass_g + propeller_g - thrust_g;
    pulling_g.max(pressing_g)
}

/// **The rules' state through an up leg.** The fields are this module's own: the parameters the
/// rules read, kept from [`Turning::new`], and the counts of samples and points running.
#[derive(Clone, Debug)]
pub struct Turning {
    parameters: RunParameters,
    /// Thrust samples over the range, running.
    over_range: u32,
    /// Unsettled points, running.
    unsettled_in_a_row: u32,
    /// The leg has been turned, by whichever rule fired first.
    turned: bool,
}

impl Turning {
    /// The rules for an experiment run with `parameters`.
    pub fn new(parameters: &RunParameters) -> Turning {
        Turning {
            parameters: parameters.clone(),
            over_range: 0,
            unsettled_in_a_row: 0,
            turned: false,
        }
    }

    /// **A new thrust sample**, from the last zero, in g, with the propeller's weight as weighed
    /// (0 before it is): `Some(Range)` when the range rule fires.
    pub fn thrust(&mut self, thrust_g: f64, propeller_g: f64) -> Option<TurnReason> {
        if self.turned {
            return None;
        }
        // Without the calibration there is no moving mass to reckon the net load from: the rule
        // cannot act, and no count runs.
        let moving_mass_g = match self.parameters.moving_mass_g {
            Some(moving_mass_g) => moving_mass_g,
            None => {
                self.over_range = 0;
                return None;
            }
        };
        // `range_percent` of `cell_rating_g`, multiplied before it is divided, so that the
        // defaults' 90 % of 100 g is exactly 90 g.
        let range_g =
            self.parameters.range_percent as f64 * self.parameters.cell_rating_g as f64 / 100.0;
        if net_load_g(thrust_g, moving_mass_g, propeller_g) > range_g {
            self.over_range += 1;
        } else {
            self.over_range = 0;
        }
        if self.over_range >= RANGE_SAMPLES {
            self.turned = true;
            return Some(TurnReason::Range);
        }
        None
    }

    /// **A dwell's analysis done**: the power rule on its means (`power_w`, `supply_v`) and the
    /// two-unsettled rule with whether this point was `unsettled`.
    pub fn dwell_done(&mut self, means: &Means, unsettled: bool) -> Option<TurnReason> {
        // The count runs whether or not the leg turns now: it is the points' own history.
        if unsettled {
            self.unsettled_in_a_row += 1;
        } else {
            self.unsettled_in_a_row = 0;
        }
        if self.turned {
            return None;
        }
        if self.power_passes(means) {
            self.turned = true;
            return Some(TurnReason::Power);
        }
        if self.unsettled_in_a_row >= UNSETTLED_IN_A_ROW {
            self.turned = true;
            return Some(TurnReason::Unsettled);
        }
        None
    }

    /// A new leg: the counts start again.
    pub fn new_leg(&mut self) {
        self.over_range = 0;
        self.unsettled_in_a_row = 0;
        self.turned = false;
    }

    /// **Whether a dwell's mean power passed the soft limit** at its mean voltage; a dwell without
    /// the INA226's means cannot be judged and turns nothing.
    fn power_passes(&self, means: &Means) -> bool {
        let power_w = match means.power_w {
            Some(power_w) => power_w,
            None => return false,
        };
        let voltage_v = match means.supply_v {
            Some(voltage_v) => voltage_v,
            None => return false,
        };
        power_w > soft_limit_w(&self.parameters, voltage_v)
    }
}
