// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/experiments.js: Experiments, `/experiments`, and Results, `/results/<id>`, the wizard's
// third step. A placeholder until the firmware lists experiments (`experiment list`): it says what
// the view will do.

const WILL_DO = [
  "This view comes with the experiments. It will list the baselines and experiments, with their " +
    "kind, date, name, propeller and state; open one to show its setup, its events and its files; " +
    "collect any ticked set, each with its base, as one ZIP from the board, with its size and the " +
    "time it will take; delete one by typing its name; retry an interrupted one; and use one as " +
    "the base of the next.",
  "Meanwhile a file on the card is at /files/<path>, and Settings' console lists a folder: " +
    "file list folder=<path>.",
];

export function enter(context) {
  const texts = [...WILL_DO];
  if (location.pathname.startsWith("/results/")) {
    let id = location.pathname.slice("/results/".length);
    try {
      id = decodeURIComponent(id);
    } catch (error) {
      // A broken %-escape in the address: the id as typed.
    }
    texts.unshift(`Results for ${id} are made on the host, by its analyzer, from the collected experiment.`);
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
