// npm.cmd install --prefix desktop/target/phase-a --ignore-scripts minecraft-data@3.120.0 minecraft-protocol@1.68.0
// Decode packets emitted by the Rust loopback test using an independent implementation.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const data = require('../target/phase-a/node_modules/minecraft-data')
const protocol = require('../target/phase-a/node_modules/minecraft-protocol')
const output = execFileSync('cargo', [
  'test','--locked','--manifest-path','desktop/Cargo.toml',
  'compressed_offline_matrix','--','--nocapture'
], {encoding: 'utf8',env: {...process.env, DISISCRAFT_TEST_CODEC:'1'}})
for (let v=763; v<=774; v++) {
  const version = data(v).version.minecraftVersion
  const readers = {}
  const seen = new Set()
  for (const row of output.matchAll(/FIXTURE (\d+) (\w+) (\w+) (\[.*\])/g)) {
    if (Number(row[1]) !== v) continue
    const [, ,state,name,bytes] = row
    const buf = Buffer.from(JSON.parse(bytes))
    const reader = readers[state] ??= protocol.createDeserializer({state,isServer:true,version})
    const { data: packet, metadata } = reader.parsePacketBuffer(buf)
    assert.equal(packet.name, name, version + ' ' + name)
    assert.equal(metadata.size,buf.length,version + ' ' + name)
    if (name==='window_click') {
      assert.equal(packet.params.slot, 9)
      assert.equal(packet.params.stateId, 12)
    }
    seen.add(name)
  }
  for(const name of ['login_start','settings','chat_command','chat_message','keep_alive',
    'position_look','held_item_slot','use_item','window_click']) {
    assert.ok(seen.has(name), version + ' missing ' + name)
  }
  console.log(version, v, seen.size, 'packets OK')
}
