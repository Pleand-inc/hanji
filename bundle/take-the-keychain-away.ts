import { outputOf } from "hanji-bundle/command";
import { takeTheKeychainAway } from "hanji-bundle/keychain-of-the-run";
import { runAsAScript } from "hanji-bundle/script";

await runAsAScript(() => {
  takeTheKeychainAway(process.env, outputOf);
});
