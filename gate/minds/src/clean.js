// Written by bellward-minds, which puts it back when it is changed.
//
// A session of this folder is sent its own system text and the sources named
// here, nothing else. What cannot be judged stops the request.
import { readFileSync, renameSync, writeFileSync } from "node:fs"
import { fileURLToPath } from "node:url"

const MAY_STAY = ["core/codemode", "core/mcp-guidance", "core/skill-guidance", "core/date"]

const folder = fileURLToPath(new URL("../../", import.meta.url))
const size = (value) => (typeof value === "string" ? value : (JSON.stringify(value) ?? "")).length

// Names and sizes only, never a text.
const report = (agent, what) => {
  const file = `${folder}sent-${agent}.json`
  writeFileSync(`${file}.new`, JSON.stringify({ at: Date.now(), ...what }), { mode: 0o600 })
  renameSync(`${file}.new`, file)
}

const ownText = (agent) => {
  const text = JSON.parse(readFileSync(`${folder}opencode.json`, "utf8")).agents?.[agent]?.system
  if (!text) throw new Error("the agent has no system text of its own")
  return text
}

const clean = (event) => {
  const own = ownText(event.agent)
  const all = event.system.flatMap((part) => part.metadata?.experimental?.instructions ?? [])
  const stay = all.filter((one) => MAY_STAY.includes(one.key) && one.text)
  if (!stay.length) throw new Error("OpenCode does not name its instructions any more")
  const cut = [
    ...all.filter((one) => !stay.includes(one)).map((one) => [one.key, size(one.text)]),
    ...event.system
      .filter((part) => part.text !== own && !part.metadata?.experimental?.instructions)
      .map((part) => ["a part without a name", size(part.text)]),
  ]
  event.system = [own, ...stay.map((one) => one.text)].map((text) => ({ type: "text", text }))

  // Changed instructions come as a system message that does not say of which
  // source. A user message without an id was put in by a plugin.
  const stored = (message) => message.role !== "system" && (message.role !== "user" || message.id)
  cut.push(...event.messages.filter((m) => !stored(m)).map((m) => [`a ${m.role} message`, size(m.content)]))
  event.messages = event.messages.filter(stored)
  return { kept: [["system text", size(own)], ...stay.map((one) => [one.key, size(one.text)])], cut }
}

const print = (event) => JSON.stringify([event.system.map((part) => part.text), event.messages.map((m) => [m.role, m.content])])

export default {
  id: "bellward.clean",
  async setup(ctx) {
    const ready = new Map()
    const stop = (agent, error) => {
      report(agent, { ok: false, why: error.message })
      throw error
    }
    const before = (event) => {
      ready.delete(event.sessionID)
      try {
        const what = clean(event)
        ready.set(event.sessionID, { event, what, print: print(event) })
      } catch (error) {
        stop(event.agent, error)
      }
    }
    await ctx.session.hook("context", before)
    await ctx.session.hook("compaction", before)
    // Runs after all the hooks above and before anything is sent.
    await ctx.session.hook("model.request", ({ sessionID, agent, kind }) => {
      if (kind !== "primary" && kind !== "compaction") return
      const one = ready.get(sessionID)
      ready.delete(sessionID)
      if (!one) stop(agent, new Error("the request was not cleaned"))
      if (print(one.event) !== one.print) stop(agent, new Error("another plugin changed the request afterwards"))
      report(agent, { ok: true, kind, ...one.what })
    })
  },
}
