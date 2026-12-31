// SPDX-License-Identifier: MIT
// node fe/test-relay.mjs /path/to/host/oneios-tool (Linux, local sockets enabled)
import {spawnSync} from "node:child_process";
import {mkdtempSync, rmSync, realpathSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {connect} from "node:net";
import assert from "node:assert/strict";

const tool = realpathSync(process.argv[2]);
for (const length of [105, 106]) {
  const cwd = mkdtempSync(join(tmpdir(), "fe-relay-"));
  try {
    const input = Buffer.alloc(length);
    const launch = spawnSync(tool, ["fwprep", "fe-wifi-once"], {cwd, input, timeout:15000});
    assert.ifError(launch.error);
    if (length !== 106) {
      assert.notEqual(launch.status, 0);
      assert(!launch.stdout.includes("@@JOIN-READY"));
      continue;
    }
    assert.equal(launch.status, 0, String(launch.stderr));
    assert.match(String(launch.stdout), /^@@JOIN-READY touch (held|unavailable)\n$/);
    // The launcher and its pipes are gone. A stale socket would refuse this connection.
    const socket = connect(join(cwd, ".fe-wifi-once"));
    socket.setTimeout(3000, () => socket.destroy(Error("relay did not finish")));
    const chunks = [];
    socket.on("data", chunk => chunks.push(chunk));
    await new Promise((resolve, reject) => {
      socket.on("connect", () => socket.end());
      socket.on("error", reject);
      socket.on("end", resolve);
    });
    assert.deepEqual(Buffer.concat(chunks), process.getuid() === 0 ? input : Buffer.alloc(0));
  } finally {
    rmSync(cwd, {force:true, recursive:true});
  }
}
console.log("Short packet rejected, detached listener reachable after launcher exit, peer policy passed.");
