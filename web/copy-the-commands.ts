const MILLISECONDS_THAT_THE_RESULT_STAYS = 2000;
const MILLISECONDS_BEFORE_THE_RESULT_IS_TOLD = 100;

const button = document.querySelector<HTMLButtonElement>("button.copy");
const told = document.querySelector(".told");
const lines = [...document.querySelectorAll("pre code > span")];

function selectTheCommands() {
  const first = lines.at(0);
  const last = lines.at(-1);
  if (first === undefined || last === undefined) return;
  getSelection()?.setBaseAndExtent(first, 0, last, last.childNodes.length);
}

function copyTheSelection() {
  const isCopied = document.execCommand("copy");
  if (isCopied) getSelection()?.removeAllRanges();
  return isCopied;
}

async function wordAfterCopying() {
  try {
    await navigator.clipboard.writeText(
      lines.map(({ textContent }) => textContent).join("\n"),
    );
    return "Copied";
  } catch {
    selectTheCommands();
    return copyTheSelection() ? "Copied" : "Selected";
  }
}

if (button !== null && told !== null) {
  const wordAtRest = button.textContent;
  let untilTheResultIsTold = 0;
  let untilTheWordGoesBack = 0;

  const forgetThePressBefore = () => {
    clearTimeout(untilTheResultIsTold);
    clearTimeout(untilTheWordGoesBack);
    told.replaceChildren();
  };

  button.addEventListener("click", async () => {
    forgetThePressBefore();
    const word = await wordAfterCopying();
    forgetThePressBefore();
    button.textContent = word;
    untilTheResultIsTold = window.setTimeout(() => {
      told.replaceChildren(word);
    }, MILLISECONDS_BEFORE_THE_RESULT_IS_TOLD);
    untilTheWordGoesBack = window.setTimeout(() => {
      button.textContent = wordAtRest;
      told.replaceChildren();
    }, MILLISECONDS_THAT_THE_RESULT_STAYS);
  });
  button.hidden = false;
}
