// Loads the built npm package (crates/wasm/pkg) in Node and checks it against vectors/memo.json:
// the wasm the package ships runs, and agrees with the Rust crates. Alice's self channel and
// outgoing tag, Bob opening Alice's handshake under its leaf's commitment (X-Wing, the AEAD and
// the commitment check), and a tagged memo sealed and opened on Alice's self channel.
//
//   node scripts/smoke-wasm.mjs
import { readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const pkg = join(root, "crates/wasm/pkg");
const wasm = await import(pathToFileURL(join(pkg, "orbinum_crypto.js")).href);
wasm.initSync({ module: readFileSync(join(pkg, "orbinum_crypto_bg.wasm")) });

const v = JSON.parse(readFileSync(join(root, "vectors/memo.json"), "utf8"));
const bytes = (hex) => Uint8Array.from(Buffer.from(hex.replace(/^0x/, ""), "hex"));
const plain = (hex) => hex.replace(/^0x/, "").toLowerCase();
const alice = bytes(v.roots.alice);
const bob = bytes(v.roots.bob);
let failed = 0;
const check = (name, ok) => {
	console.log(`${ok ? "ok  " : "FAIL"} ${name}`);
	if (!ok) failed += 1;
};

check("selfChannel", plain(wasm.selfChannel(alice, v.account)) === plain(v.self_channel));
check("outgoingTag", plain(wasm.outgoingTag(alice, v.account, 0n)) === plain(v.outgoing_tag_0));

const opened = wasm.openHandshake(bob, v.account, v.handshake_cm, bytes(v.handshake));
const handshake = opened && JSON.parse(opened);
check(
	"openHandshake",
	handshake !== undefined &&
		plain(handshake.channel) === plain(v.handshake_channel) &&
		String(handshake.note.value) === String(v.note.value),
);
check("openHandshake under another commitment", wasm.openHandshake(bob, v.account, v.self_cm, bytes(v.handshake)) === undefined);

const note = JSON.stringify({ value: String(v.note.value), asset: v.note.asset, blinding: v.note.blinding });
const memo = wasm.sealTagged(v.self_channel, 2, v.alice_owner, note);
const tagged = wasm.openTagged(v.self_channel, 2, v.self_cm, memo);
check("sealTagged and openTagged", tagged !== undefined && String(JSON.parse(tagged).value) === String(v.note.value));
check("sealTagged matches the Rust crate", Buffer.from(memo).toString("hex") === plain(v.self_memo_n2));

if (failed) {
	console.error(`${failed} check(s) failed`);
	process.exit(1);
}
