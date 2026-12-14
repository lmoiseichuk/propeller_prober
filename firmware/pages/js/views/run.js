// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/run.js: Run, `/run`, the wizard's second step. A placeholder until the firmware runs
// experiments: it says what the view will do. Meanwhile Settings' console, with its status lines
// shown, gives every field of the status line as it comes.

const WILL_DO = [
  "This view comes with the experiments. It will show the progress, sweep, leg, point, phase and " +
    "time left; the live speed beside its target, the throttle, thrust, current, power, the ESC's " +
    "temperature and each microphone's level; the watch's nearest rule and its share of its band; " +
    "and each dwell's point as it finishes, in a table and on a chart.",
  "After a stop it will show the red banner in the board's words, then Retry or End.",
  "A reload or a closed tab in a run, with no other page or console attached, stops the motor: " +
    "every view already asks before leaving while an experiment runs.",
];

export function enter(context) {
  const paragraphs = WILL_DO.map((text) => {
    const paragraph = document.createElement("p");
    paragraph.textContent = text;
    return paragraph;
  });
  context.section.querySelector(".view-body").replaceChildren(...paragraphs);
}

export function leave() {
  // Nothing to let go: this view subscribes to nothing.
}
