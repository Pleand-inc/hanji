import { X509Certificate } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { commandThatOpens, type Identity } from "hanji-bundle/certificate";
import {
  SECRET_OF_THE_CERTIFICATE,
  SECRET_OF_THE_PASSWORD,
  type Secrets,
  SECRETS,
} from "hanji-bundle/certificate-of-the-releases";
import type { Start } from "hanji-bundle/command";
import { NAME_OF_THE_CERTIFICATE } from "hanji-bundle/signing";
import * as z from "zod";

const BASE64 =
  /^(?:[A-Za-z\d+/]{4})*(?:[A-Za-z\d+/]{4}|[A-Za-z\d+/]{3}=|[A-Za-z\d+/]{2}==)$/;

const ONE_CERTIFICATE =
  /-----BEGIN CERTIFICATE-----[^-]+-----END CERTIFICATE-----/g;

const givenSecrets = z.object({
  [SECRET_OF_THE_CERTIFICATE]: z.string().min(1),
  [SECRET_OF_THE_PASSWORD]: z.string().min(1),
}) satisfies z.ZodType<Secrets>;

export function secretsIn(environment: NodeJS.ProcessEnv) {
  const missing = SECRETS.filter((name) => (environment[name] ?? "") === "");
  if (missing.length > 0) {
    throw new Error(
      `no value is given for ${missing.join(" and ")}: set each as a secret of the environment release`,
    );
  }
  return givenSecrets.parse(environment);
}

export function writeTheIdentityInto(folder: string, secrets: Secrets) {
  const certificate = secrets[SECRET_OF_THE_CERTIFICATE];
  if (!BASE64.test(certificate)) {
    throw new Error(`${SECRET_OF_THE_CERTIFICATE} is not base64 on one line`);
  }
  const file = join(folder, "identity.p12");
  writeFileSync(file, Buffer.from(certificate, "base64"), { mode: 0o600 });
  return {
    file,
    password: secrets[SECRET_OF_THE_PASSWORD],
  } satisfies Identity;
}

function textOf(identity: Identity, start: Start) {
  try {
    return start(commandThatOpens(identity));
  } catch (error) {
    throw new Error(
      `${SECRET_OF_THE_PASSWORD} does not open the certificate of ${SECRET_OF_THE_CERTIFICATE}`,
      { cause: error },
    );
  }
}

export function certificateIn(identity: Identity, start: Start) {
  const found = textOf(identity, start).match(ONE_CERTIFICATE) ?? [];
  const [text] = found;
  if (text === undefined || found.length > 1) {
    throw new Error(
      `${SECRET_OF_THE_CERTIFICATE} holds ${found.length} certificates and not one`,
    );
  }
  const certificate = new X509Certificate(text);
  if (certificate.subject !== `CN=${NAME_OF_THE_CERTIFICATE}`) {
    throw new Error(
      `the certificate of ${SECRET_OF_THE_CERTIFICATE} has another name than "${NAME_OF_THE_CERTIFICATE}": ${certificate.subject}`,
    );
  }
  return certificate;
}
