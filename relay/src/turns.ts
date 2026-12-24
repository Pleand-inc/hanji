export class Turns {
  #last = Promise.resolve();

  async take<Result>(work: () => Promise<Result>) {
    const result = this.#last.then(work);
    this.#last = result.then(
      () => undefined,
      () => undefined,
    );
    return await result;
  }
}
