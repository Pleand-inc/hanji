import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createPublicKey, verify } from "node:crypto";
import { mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

const VERSION = "7.8.9";
const COMMIT = "0123abc";

const STATUS = {
  answered: 0,
  notUnderstood: 10,
  noEnclave: 11,
  notRestored: 13,
  notConfirmed: 14,
} as const;

const KIND = {
  makeAKey: 1,
  givePublicKey: 2,
  sign: 3,
  signAfterAsking: 4,
  tellWhetherThereIsAnEnclave: 5,
} as const;

const KEY_THAT_SIGNS_ALONE = Buffer.from([1]);
const KEY_THAT_ASKS_FOR_A_PERSON = Buffer.from([2]);
const NO_KEY = Buffer.from("no key of an enclave");
const MESSAGE = Buffer.from("a message to sign");
const REASON = Buffer.from("hanji-enclave의 테스트에 서명");

const folder = mkdtempSync(join(tmpdir(), "hanji-enclave-of-a-test-"));
const program = join(folder, "hanji-enclave");

after(() => {
  rmSync(folder, { recursive: true, force: true });
});

function buildTheProgram() {
  const sources = join(import.meta.dirname, "..", "Sources");
  const build = join(folder, "Build.swift");
  writeFileSync(
    build,
    `enum Build {\n  static let version = "${VERSION}"\n  static let commit = "${COMMIT}"\n}\n`,
  );
  const files = readdirSync(sources)
    .filter((file) => file.endsWith(".swift") && file !== "Build.swift")
    .map((file) => join(sources, file));
  const run = spawnSync(
    "swiftc",
    ["-O", "-swift-version", "6", "-o", program, build, ...files],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
}

function field(bytes: Buffer) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(bytes.length);
  return Buffer.concat([length, bytes]);
}

type KindOfNoRequest = 0 | 6;
type KindByte = (typeof KIND)[keyof typeof KIND] | KindOfNoRequest;

function requestOf(kind: KindByte, ...fields: Buffer[]) {
  return Buffer.concat([Buffer.from([kind]), ...fields.map(field)]);
}

function runWith(request: Buffer, ...words: string[]) {
  return spawnSync(program, words, { input: request });
}

function answerTo(request: Buffer) {
  const run = runWith(request);
  assert.equal(run.status, STATUS.answered, run.stderr.toString());
  return run.stdout;
}

type Status = (typeof STATUS)[keyof typeof STATUS];

function assertRefused(request: Buffer, status: Status) {
  const run = runWith(request);
  assert.equal(run.status, status, run.stderr.toString());
  assert.equal(run.stdout.length, 0);
  assert.match(run.stderr.toString(), /^.+\n$/s);
}

function newKey(kind: Buffer) {
  return answerTo(requestOf(KIND.makeAKey, kind));
}

function publicKeyOf(wrapped: Buffer) {
  return answerTo(requestOf(KIND.givePublicKey, wrapped));
}

function verifiesWith(publicKey: Buffer, signature: Buffer) {
  const key = createPublicKey({
    format: "jwk",
    key: {
      kty: "EC",
      crv: "P-256",
      x: publicKey.subarray(1, 33).toString("base64url"),
      y: publicKey.subarray(33, 65).toString("base64url"),
    },
  });
  return verify(
    "sha256",
    MESSAGE,
    { key, dsaEncoding: "ieee-p1363" },
    signature,
  );
}

buildTheProgram();

const hasAnEnclave =
  runWith(requestOf(KIND.tellWhetherThereIsAnEnclave)).stdout[0] === 1;
const hasAPerson = process.env.HANJI_ENCLAVE_TEST_WITH_A_PERSON === "1";

const onlyWithAnEnclave = {
  skip: hasAnEnclave ? false : "this computer has no Secure Enclave",
};
const onlyWithoutAnEnclave = {
  skip: hasAnEnclave ? "this computer has a Secure Enclave" : false,
};
const onlyWithAPerson = {
  skip:
    hasAnEnclave && hasAPerson
      ? false
      : "needs a Secure Enclave and a person, told by HANJI_ENCLAVE_TEST_WITH_A_PERSON=1",
};

test("--version prints the version and the commit that the build passed in", () => {
  const run = runWith(Buffer.alloc(0), "--version");
  assert.equal(run.status, STATUS.answered);
  assert.equal(run.stdout.toString(), `hanji-enclave ${VERSION} ${COMMIT}\n`);
});

test("another argument is not understood", () => {
  const run = runWith(
    requestOf(KIND.tellWhetherThereIsAnEnclave),
    "--versions",
  );
  assert.equal(run.status, STATUS.notUnderstood);
  assert.equal(run.stdout.length, 0);
});

const REQUESTS_THAT_ARE_NOT_UNDERSTOOD = {
  "an empty request": Buffer.alloc(0),
  "a request of kind 0": requestOf(0),
  "a request of kind 6": requestOf(6),
  "a length that is cut": Buffer.from([KIND.givePublicKey, 0, 0, 0]),
  "a field that is cut": requestOf(KIND.givePublicKey, NO_KEY).subarray(0, -1),
  "a key to make without its kind": requestOf(KIND.makeAKey),
  "a key to make of kind 0": requestOf(KIND.makeAKey, Buffer.from([0])),
  "a key to make of kind 3": requestOf(KIND.makeAKey, Buffer.from([3])),
  "a kind of key of two bytes": requestOf(KIND.makeAKey, Buffer.from([1, 1])),
  "a public key of no key": requestOf(KIND.givePublicKey),
  "a signature without a message": requestOf(KIND.sign, NO_KEY),
  "a signature that brings a reason": requestOf(
    KIND.sign,
    NO_KEY,
    REASON,
    MESSAGE,
  ),
  "a question without a reason": requestOf(
    KIND.signAfterAsking,
    NO_KEY,
    MESSAGE,
  ),
  "a question with an empty reason": requestOf(
    KIND.signAfterAsking,
    NO_KEY,
    Buffer.alloc(0),
    MESSAGE,
  ),
  "a question whose reason is not UTF-8": requestOf(
    KIND.signAfterAsking,
    NO_KEY,
    Buffer.from([0xff]),
    MESSAGE,
  ),
  "the question for an enclave with a field": requestOf(
    KIND.tellWhetherThereIsAnEnclave,
    MESSAGE,
  ),
};

for (const [name, request] of Object.entries(
  REQUESTS_THAT_ARE_NOT_UNDERSTOOD,
)) {
  test(`${name} is not understood`, () => {
    assertRefused(request, STATUS.notUnderstood);
  });
}

const REQUESTS_THAT_NEED_AN_ENCLAVE = {
  "a device key": requestOf(KIND.makeAKey, KEY_THAT_SIGNS_ALONE),
  "an approval key": requestOf(KIND.makeAKey, KEY_THAT_ASKS_FOR_A_PERSON),
  "a public key": requestOf(KIND.givePublicKey, NO_KEY),
  "a signature": requestOf(KIND.sign, NO_KEY, MESSAGE),
  "a signature after a question": requestOf(
    KIND.signAfterAsking,
    NO_KEY,
    REASON,
    MESSAGE,
  ),
};

for (const [name, request] of Object.entries(REQUESTS_THAT_NEED_AN_ENCLAVE)) {
  test(
    `without a Secure Enclave: ${name} is refused with no secure enclave`,
    onlyWithoutAnEnclave,
    () => {
      assertRefused(request, STATUS.noEnclave);
    },
  );
}

test(
  "without a Secure Enclave: the answer on whether there is one is 0",
  onlyWithoutAnEnclave,
  () => {
    assert.deepEqual(
      answerTo(requestOf(KIND.tellWhetherThereIsAnEnclave)),
      Buffer.from([0]),
    );
  },
);

test(
  "with a Secure Enclave: the answer on whether there is one is 1",
  onlyWithAnEnclave,
  () => {
    assert.deepEqual(
      answerTo(requestOf(KIND.tellWhetherThereIsAnEnclave)),
      Buffer.from([1]),
    );
  },
);

test(
  "with a Secure Enclave: the device key and the approval key differ, and each gives its public key without a question",
  onlyWithAnEnclave,
  () => {
    const publicKeys = [KEY_THAT_SIGNS_ALONE, KEY_THAT_ASKS_FOR_A_PERSON].map(
      (kind) => publicKeyOf(newKey(kind)),
    );
    for (const publicKey of publicKeys) {
      assert.equal(publicKey.length, 65);
      assert.equal(publicKey[0], 4);
    }
    assert.notDeepEqual(publicKeys[0], publicKeys[1]);
  },
);

test(
  "with a Secure Enclave: a signature of the device key verifies with the device key alone",
  onlyWithAnEnclave,
  () => {
    const deviceKey = newKey(KEY_THAT_SIGNS_ALONE);
    const approvalKey = newKey(KEY_THAT_ASKS_FOR_A_PERSON);
    const signature = answerTo(requestOf(KIND.sign, deviceKey, MESSAGE));
    assert.equal(signature.length, 64);
    assert.equal(verifiesWith(publicKeyOf(deviceKey), signature), true);
    assert.equal(verifiesWith(publicKeyOf(approvalKey), signature), false);
  },
);

const REQUESTS_WITH_BYTES_THAT_ARE_NO_KEY = {
  "the public key": requestOf(KIND.givePublicKey, NO_KEY),
  "a signature": requestOf(KIND.sign, NO_KEY, MESSAGE),
  "a signature after a question": requestOf(
    KIND.signAfterAsking,
    NO_KEY,
    REASON,
    MESSAGE,
  ),
};

for (const [name, request] of Object.entries(
  REQUESTS_WITH_BYTES_THAT_ARE_NO_KEY,
)) {
  test(
    `with a Secure Enclave: ${name} of bytes that are no key is refused as not restored`,
    onlyWithAnEnclave,
    () => {
      assertRefused(request, STATUS.notRestored);
    },
  );
}

test(
  "with a Secure Enclave and a person who confirms: a signature of the approval key verifies with the approval key alone",
  onlyWithAPerson,
  () => {
    const deviceKey = newKey(KEY_THAT_SIGNS_ALONE);
    const approvalKey = newKey(KEY_THAT_ASKS_FOR_A_PERSON);
    const reason = Buffer.from("서명하는 테스트를 위해 확인");
    const signature = answerTo(
      requestOf(KIND.signAfterAsking, approvalKey, reason, MESSAGE),
    );
    assert.equal(verifiesWith(publicKeyOf(approvalKey), signature), true);
    assert.equal(verifiesWith(publicKeyOf(deviceKey), signature), false);
  },
);

test(
  "with a Secure Enclave and a person who cancels: nothing is signed",
  onlyWithAPerson,
  () => {
    const approvalKey = newKey(KEY_THAT_ASKS_FOR_A_PERSON);
    const reason = Buffer.from("취소하는 테스트를 위해 취소를 눌러 확인");
    assertRefused(
      requestOf(KIND.signAfterAsking, approvalKey, reason, MESSAGE),
      STATUS.notConfirmed,
    );
  },
);
