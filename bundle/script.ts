export async function runAsAScript(work: () => unknown) {
  try {
    await work();
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    process.exitCode = 1;
  }
}

export function wordsOfTheScript(names: string[]) {
  const words = process.argv.slice(2);
  if (words.length !== names.length) {
    throw new Error(
      `the script takes ${names.length} words: ${names.map((name) => `<${name}>` as const).join(" ")}`,
    );
  }
  return words;
}
