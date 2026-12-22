# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The analyzer's own modules, beside tools/analyze.py, which stays the program: its command line,
its orchestration and its report's words. Each module here holds one part of the work that stands
on its own: report_html, the page for a browser made from report.md; bringup, bring-up's checks on
the loose recordings, their numbers and verdicts; air, the room's air and the wake's pressure: the
air's density, the SDP810's correction, the average loading and the ring of the disc the wake probe
samples; health, the board's own health over a run, health.csv read, summed up and written into the
report; vibration, the vibration's watch and ceiling a run had, its stops in words, and the part of
the vibration section that sets each dwell's levels beside them."""
