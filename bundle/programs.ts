export const PROGRAM_OF_THE_WINDOW = "hanji";

export const PROGRAM_OF_THE_ENCLAVE = "hanji-enclave";

export const PROGRAM_OF_THE_SERVICE = "hanji-service";

export const PROGRAMS = [
  PROGRAM_OF_THE_WINDOW,
  "hanji-app",
  "hanji-holder",
  PROGRAM_OF_THE_ENCLAVE,
  PROGRAM_OF_THE_SERVICE,
] as const;

export const PROGRAMS_IN_SWIFT = [
  PROGRAM_OF_THE_WINDOW,
  PROGRAM_OF_THE_ENCLAVE,
  PROGRAM_OF_THE_SERVICE,
] as const;

export type Program = (typeof PROGRAMS)[number];

export const PROCESSORS = ["arm64", "x86_64"] as const;

export type Processor = (typeof PROCESSORS)[number];

export const OLDEST_MACOS = "14.0";

export const IDENTIFIER = "kr.co.salesmaker.hanji";

export const IDENTIFIER_OF_THE_PACKAGE = `${IDENTIFIER}.package` as const;

export function identifierOf(program: Program) {
  if (program === PROGRAM_OF_THE_WINDOW) {
    return IDENTIFIER;
  }
  return `${IDENTIFIER}.${program.replace("hanji-", "")}` as const;
}
