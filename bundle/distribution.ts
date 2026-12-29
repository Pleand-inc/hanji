import {
  IDENTIFIER_OF_THE_PACKAGE,
  OLDEST_MACOS,
  PROCESSORS,
} from "hanji-bundle/programs";

const TEXT_ON_AN_OLDER_MACOS =
  "hanji를 설치하지 못했어요. macOS 14 이상에서 설치해 주세요";

export const FUNCTION_THAT_CHECKS_THE_VERSION = `function isTooOld(version) {
  return parseInt(version, 10) < ${Number.parseInt(OLDEST_MACOS, 10)};
}
function runsOnThisMac() {
  return runsOn(system.version.ProductVersion);
}
function runsOn(version) {
  if (!isTooOld(version)) {
    return true;
  }
  my.result.title = 'hanji';
  my.result.message = '${TEXT_ON_AN_OLDER_MACOS}';
  my.result.type = 'Fatal';
  return false;
}` as const;

export function distributionOf(version: string, component: string) {
  return `<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
  <title>hanji</title>
  <options customize="never" require-scripts="false" hostArchitectures="${PROCESSORS.join(",")}"/>
  <domains enable_anywhere="false" enable_currentUserHome="false" enable_localSystem="true"/>
  <installation-check script="runsOnThisMac()"/>
  <script><![CDATA[
${FUNCTION_THAT_CHECKS_THE_VERSION}
]]></script>
  <choices-outline>
    <line choice="hanji"/>
  </choices-outline>
  <choice id="hanji" title="hanji" visible="false">
    <pkg-ref id="${IDENTIFIER_OF_THE_PACKAGE}"/>
  </choice>
  <pkg-ref id="${IDENTIFIER_OF_THE_PACKAGE}" version="${version}" onConclusion="none">${component}</pkg-ref>
</installer-gui-script>
` as const;
}
