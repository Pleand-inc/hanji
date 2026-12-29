import { outputOf } from "hanji-bundle/command";
import { takeTheCertificateIn } from "hanji-bundle/keychain-of-the-run";
import { runAsAScript } from "hanji-bundle/script";

await runAsAScript(() => {
  takeTheCertificateIn(process.env, outputOf, console.log);
});
