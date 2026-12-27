export function failureOf(call: () => unknown) {
  try {
    call();
  } catch (error) {
    if (error instanceof Error) return error.message;
    throw error;
  }
  throw new Error("the call ended without a failure, and one was expected");
}
