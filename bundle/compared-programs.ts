export const COMPARED_PROGRAMS = [
  { name: "hanji", process: "hanji", count: 1 },
  { name: "hanji-app", process: "hanji-app", count: 1 },
  { name: "hanji-holder", process: "hanji-holder", count: 1 },
  { name: "Ghostty", process: "ghostty", count: 1 },
  { name: "herdr", process: "herdr", count: 2 },
] as const;

export type ComparedProgram = (typeof COMPARED_PROGRAMS)[number]["name"];

export type Side = { name: string; programs: readonly ComparedProgram[] };

export type Comparison = { ours: Side; replaced: Side };

export const COMPARISONS = [
  {
    ours: { name: "hanji", programs: ["hanji", "hanji-app", "hanji-holder"] },
    replaced: {
      name: "Ghostty and herdr together",
      programs: ["Ghostty", "herdr"],
    },
  },
  {
    ours: {
      name: "hanji without its window",
      programs: ["hanji-app", "hanji-holder"],
    },
    replaced: { name: "herdr", programs: ["herdr"] },
  },
] as const satisfies Comparison[];
