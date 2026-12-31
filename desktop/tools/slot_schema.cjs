// Compile the subset of ProtoDef used by item components to bounded skip operations.
// Never silently skip unknown encodings. A new schema must pass this compiler first.
const assert = require('node:assert/strict')
function build(types) {
  if (!types.SlotComponent) return {components: [], effect: 'Empty'}
  function compile(t) {
    if (typeof t === 'string') {
      switch (t) {
        case 'void': return 'Empty'
        case 'bool': case 'i8': case 'u8': return {Bytes: 1}
        case 'i32': case 'f32': return {Bytes: 4}
        case 'f64': case 'i64': case 'position': return {Bytes: 8}
        case 'UUID': return {Bytes: 16}
        case 'varint': case 'SlotComponentType': return 'Var'
        case 'string': return 'String'
        case 'anonymousNbt': case 'anonOptionalNbt': return 'Nbt'
        case 'Slot': return 'Slot'
        case 'SlotComponent': return 'Component'
        case 'ItemEffectDetail': return 'Effect'
      }
      assert.ok(types[t] && types[t] !== 'native', t)
      return compile(types[t])
    }
    const [kind, args] = t
    switch (kind) {
      case 'option': return {Optional: compile(args)}
      case 'mapper': return compile(args.type)
      case 'registryEntryHolder': return {Holder: compile(args.otherwise.type)}
      case 'registryEntryHolderSet':
        assert.equal(args.base.type, 'string')
        assert.equal(args.otherwise.type, 'varint')
        return 'Set'
      case 'array':
        assert.equal(args.countType, 'varint')
        return {List: compile(args.type)}
      case 'container': {
        const steps = []
        for (let i = 0; i < args.length; i++) {
          const field = args[i]
          if (args[i+1]?.type[0] !== 'switch') {
            steps.push(compile(field.type))
            continue
          }
          const branch = args[++i].type[1]
          assert.equal(branch.compareTo, field.name)
          const bool = field.type === 'bool'
          if (!bool) {
            assert.equal(field.type[0], 'mapper')
            assert.equal(field.type[1].type, 'varint')
          }
          const keys = bool ? ['false', 'true'] : field.type[1].mappings
          const choices = Object.keys(keys).map((id, j) => {
            assert.equal(Number(id), j)
            return compile(branch.fields[keys[id]] ?? branch.default ?? 'void')
          })
          steps.push(bool ? {Flag: choices} : {Choice: choices})
        }
        return {Sequence: steps}
      }
      default: throw Error('missing codec ' + kind)
    }
  }
  const fields = types.SlotComponent[1][1].type[1].fields
  const components = Object.entries(types.SlotComponentType[1].mappings).map(([id, name], i) => {
    assert.equal(Number(id), i)
    assert.ok(fields[name], name)
    return [name, compile(fields[name])]
  })
  return {components, effect: compile(types.ItemEffectDetail)}
}

module.exports = function (db) {
  const names = new Map()
  const items = []
  const versions = db.map(d => {
    const ids = []
    for (const item of d.itemsArray) {
      if (!names.has(item.name)) {
        names.set(item.name, items.length)
        items.push([item.name, 0])
      }
      const index = names.get(item.name)
      // Some early registries use 1 as a placeholder for every non-stackable item.
      items[index][1] = Math.max(items[index][1], item.maxDurability ?? 0)
      ids[item.id] = index
    }
    return JSON.stringify({ids, ...build(d.protocol.types)})
  })
  return '{"items":' + JSON.stringify(items) + ',\n"versions":[\n' + versions.join(',\n') + '\n]}\n'
}
