// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/setup.js: Set up, `/setup`, the wizard's first step. A placeholder until the firmware runs
// `experiment new`, `set`, `draft`, `check` and `start`: it says what the view will do, and the
// kind of experiment Home asked for (`?kind=`).

const WILL_DO = [
  "This view comes with the experiment engine. It will make a new experiment's draft on the board " +
    "and set each field as it is typed: the name and a description; the propeller, its diameter, " +
    "blades, material and a mass from a scale; the sweep, its start, top, steps up and down, down " +
    "offset, dwell and sweeps; and the base, a saved experiment to compare with, with Copy its points.",
  "After each change it will show the board's check: the points per leg, the minutes, the card's " +
    "megabytes, the weighed mass, the propeller's strength limit beside the supply's top speed, and " +
    "every finding, refusals in red, warnings in amber, notes in grey.",
  "Start will stay disabled while a refusal stands; pressed, it will ask once with that summary, " +
    "then start the experiment and open Run.",
];

export function enter(context) {
  const kind = new URLSearchParams(location.search).get("kind");
  const texts = [...WILL_DO];
  if (kind === "baseline") {
    texts.unshift("Asked for: a baseline, the motor alone, with no propeller.");
  } else if (kind === "propeller") {
    texts.unshift("Asked for: an experiment with a propeller.");
  }
  const paragraphs = texts.map((text) => {
    const paragraph = document.createElement("p");
    paragraph.textContent = text;
    return paragraph;
  });
  context.section.querySelector(".view-body").replaceChildren(...paragraphs);
}

export function leave() {
  // Nothing to let go: this view subscribes to nothing.
}
