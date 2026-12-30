import {
  type BuildFacts,
  versionOfThreeNumbers,
} from "hanji-bundle/build-facts";
import type { Start } from "hanji-bundle/command";
import { NAME_OF_THE_ICON } from "hanji-bundle/icon";
import {
  IDENTIFIER,
  identifierOf,
  OLDEST_MACOS,
  PROGRAM_OF_THE_SERVICE,
  PROGRAM_OF_THE_WINDOW,
} from "hanji-bundle/programs";

type PlainInformation = Record<string, string | boolean>;

type Service = Record<string, string | PlainInformation>;

export type Information = Record<string, string | boolean | Service[]>;

export const PLUTIL = "/usr/bin/plutil";

const KEY_OF_THE_VERSION = "CFBundleShortVersionString";

const KEY_OF_THE_BUILD = "CFBundleVersion";

export const KEYS_OF_THE_VERSION = [KEY_OF_THE_VERSION, KEY_OF_THE_BUILD];

const REASONS_FOR_PERMISSIONS = {
  NSMicrophoneUsageDescription:
    "터미널에서 실행한 프로그램이 마이크를 사용하려고 해요",
  NSCameraUsageDescription:
    "터미널에서 실행한 프로그램이 카메라를 사용하려고 해요",
  NSAppleEventsUsageDescription:
    "터미널에서 실행한 프로그램이 다른 앱을 제어하려고 해요",
  NSContactsUsageDescription:
    "터미널에서 실행한 프로그램이 연락처를 사용하려고 해요",
  NSCalendarsUsageDescription:
    "터미널에서 실행한 프로그램이 캘린더를 사용하려고 해요",
  NSCalendarsFullAccessUsageDescription:
    "터미널에서 실행한 프로그램이 캘린더를 사용하려고 해요",
  NSCalendarsWriteOnlyAccessUsageDescription:
    "터미널에서 실행한 프로그램이 캘린더에 일정을 추가하려고 해요",
  NSPhotoLibraryUsageDescription:
    "터미널에서 실행한 프로그램이 사진을 사용하려고 해요",
  NSPhotoLibraryAddUsageDescription:
    "터미널에서 실행한 프로그램이 사진을 추가하려고 해요",
  NSLocationUsageDescription:
    "터미널에서 실행한 프로그램이 현재 위치를 사용하려고 해요",
  NSLocationWhenInUseUsageDescription:
    "터미널에서 실행한 프로그램이 현재 위치를 사용하려고 해요",
  NSLocalNetworkUsageDescription:
    "터미널에서 실행한 프로그램이 로컬 네트워크의 기기에 연결하려고 해요",
  NSBluetoothAlwaysUsageDescription:
    "터미널에서 실행한 프로그램이 Bluetooth를 사용하려고 해요",
  NSSpeechRecognitionUsageDescription:
    "터미널에서 실행한 프로그램이 음성 인식을 사용하려고 해요",
} as const;

function informationOfTheBuild({
  version,
  commit,
}: Pick<BuildFacts, "version" | "commit">) {
  return {
    CFBundleInfoDictionaryVersion: "6.0",
    CFBundlePackageType: "APPL",
    CFBundleDevelopmentRegion: "ko",
    [KEY_OF_THE_VERSION]: version,
    [KEY_OF_THE_BUILD]: version,
    HanjiCommit: commit,
    LSMinimumSystemVersion: OLDEST_MACOS,
    NSPrincipalClass: "NSApplication",
  } satisfies Information;
}

export function informationOfTheService(
  facts: Pick<BuildFacts, "version" | "commit">,
) {
  return {
    ...informationOfTheBuild(facts),
    CFBundleIdentifier: identifierOf(PROGRAM_OF_THE_SERVICE),
    CFBundleName: PROGRAM_OF_THE_SERVICE,
    CFBundleExecutable: PROGRAM_OF_THE_SERVICE,
    LSBackgroundOnly: true,
    NSServices: [
      {
        NSMenuItem: { default: "hanji 빠른 터미널 열기" },
        NSMessage: "quickTerminal",
        NSPortName: PROGRAM_OF_THE_SERVICE,
        NSRequiredContext: {},
      },
    ],
  } satisfies Information;
}

export function informationOf(facts: Pick<BuildFacts, "version" | "commit">) {
  return {
    ...informationOfTheBuild(facts),
    CFBundleIdentifier: IDENTIFIER,
    CFBundleName: "hanji",
    CFBundleExecutable: PROGRAM_OF_THE_WINDOW,
    CFBundleIconFile: NAME_OF_THE_ICON,
    NSHighResolutionCapable: true,
    ...REASONS_FOR_PERMISSIONS,
  } satisfies Information;
}

function escaped(text: string) {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

function dictionaryOf<Value>(
  information: Record<string, Value>,
  write: (value: Value) => string,
) {
  const entries = Object.entries(information).map(
    ([key, value]) =>
      `  <key>${escaped(key)}</key>\n  ${write(value)}` as const,
  );
  return `<dict>\n${entries.join("\n")}\n</dict>` as const;
}

function arrayOf(elements: string[]) {
  return `<array>\n${elements.join("\n")}\n</array>` as const;
}

function plainElementOf(value: PlainInformation[string]) {
  if (typeof value === "string") {
    return `<string>${escaped(value)}</string>` as const;
  }
  return value ? "<true/>" : "<false/>";
}

function elementOfAService(value: Service[string]) {
  return typeof value === "string"
    ? plainElementOf(value)
    : dictionaryOf(value, plainElementOf);
}

function elementOf(value: Information[string]) {
  return Array.isArray(value)
    ? arrayOf(value.map((service) => dictionaryOf(service, elementOfAService)))
    : plainElementOf(value);
}

function propertyListAround(content: string) {
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
${content}
</plist>
` as const;
}

export function propertyListOf(information: Information) {
  return propertyListAround(dictionaryOf(information, elementOf));
}

export function propertyListOfEach(all: Information[]) {
  return propertyListAround(
    arrayOf(all.map((information) => dictionaryOf(information, elementOf))),
  );
}

export function versionNamedBy(place: string, start: Start) {
  return versionOfThreeNumbers.parse(
    start({
      program: PLUTIL,
      words: ["-extract", KEY_OF_THE_VERSION, "raw", "-o", "-", place],
    }).trimEnd(),
  );
}
