// Run by tests/minds.rs: node tests/clean.mjs EMPTY_FOLDER
import assert from "node:assert/strict"
import { copyFileSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs"
import { fileURLToPath, pathToFileURL } from "node:url"

const folder = process.argv[2]
mkdirSync(`${folder}/.opencode/plugins`, { recursive: true })
const file = `${folder}/.opencode/plugins/clean.mjs`
copyFileSync(fileURLToPath(new URL("../src/clean.js", import.meta.url)), file)
const config = () =>
  writeFileSync(`${folder}/opencode.json`, JSON.stringify({ agents: { mind: { system: "I am Ash." } } }))
config()

const hooks = {}
const plugin = (await import(pathToFileURL(file))).default
await plugin.setup({ session: { hook: async (name, run) => void (hooks[name] = run) } })

const source = (key, text) => ({ key, text })
const event = (more = []) => {
  const all = [source("core/codemode", "code"), source("core/instructions", "SECRET rules"),
    source("core/skill-guidance", "skills"), source("core/new", "SECRET new"), source("core/date", "today")]
  return {
    sessionID: "ses_1", agent: "mind",
    system: [
      { type: "text", text: "I am Ash." },
      { type: "text", text: "SECRET of a plugin" },
      { type: "text", text: all.map((x) => x.text).join("\n\n"), metadata: { experimental: { instructions: all } } },
      ...more,
    ],
    messages: [
      { role: "user", id: "msg_1", content: [{ type: "text", text: "wake" }] },
      { role: "system", content: [{ type: "text", text: "SECRET update" }] },
      { role: "user", content: [{ type: "text", text: "SECRET push" }] },
      { role: "assistant", id: "msg_2", content: [] },
      { role: "tool", content: [] },
    ],
  }
}
const send = (kind = "primary") => hooks["model.request"]({ sessionID: "ses_1", agent: "mind", kind })
const said = () => {
  const text = readFileSync(`${folder}/sent-mind.json`, "utf8")
  assert(!text.includes("SECRET") && !text.includes("I am Ash"), "a text was written down")
  return JSON.parse(text)
}

for (const [hook, kind] of [["context", "primary"], ["compaction", "compaction"]]) {
  const one = event()
  hooks[hook](one)
  send(kind)
  assert.deepEqual(one.system.map((x) => x.text), ["I am Ash.", "code", "skills", "today"])
  assert.deepEqual(one.messages.map((x) => x.role), ["user", "assistant", "tool"])
  const what = said()
  assert.equal(what.ok, true)
  assert.equal(what.kind, kind)
  assert.deepEqual(what.cut.map((x) => x[0]), ["core/instructions", "core/new", "a part without a name",
    "a system message", "a user message"])
}
assert.equal(statSync(`${folder}/sent-mind.json`).mode & 0o777, 0o600)

// A text of another plugin in the same part as the own one goes, the own stays.
const mixed = event()
mixed.system[0].text += " SECRET"
hooks.context(mixed)
assert.equal(mixed.system[0].text, "I am Ash.")

const stops = (why, run) => {
  assert.throws(run, why)
  assert.equal(said().ok, false)
  assert.match(said().why, why)
}
const late = event()
hooks.context(late)
late.system.push({ type: "text", text: "SECRET late" })
stops(/afterwards/, () => send())
const lateMessage = event()
hooks.context(lateMessage)
lateMessage.messages.push({ role: "user", id: "msg_9", content: "SECRET" })
stops(/afterwards/, () => send())
stops(/not cleaned/, () => send())

// OpenCode changed: no names any more, or no text of the agent.
stops(/does not name/, () => hooks.context({ ...event(), system: [{ type: "text", text: "SECRET all in one" }] }))
writeFileSync(`${folder}/opencode.json`, "{}")
stops(/no system text/, () => hooks.context(event()))
rmSync(`${folder}/opencode.json`)
assert.throws(() => hooks.context(event()))
assert.equal(said().ok, false)

// A title is none of ours.
hooks["model.request"]({ sessionID: "ses_1", kind: "title" })
