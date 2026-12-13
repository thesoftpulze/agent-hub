<script setup lang="ts">
import { computed, ref } from "vue"

type Line =
  | { kind: "you" | "reply" | "tool"; text: string }
  | { kind: "ask"; text: string }

type Agent = {
  name: string
  role: string
  color: string
  model: string
  now: string
  busy?: boolean
  lines: Line[]
}

const agents: Agent[] = [
  {
    name: "main",
    role: "Manages the others",
    color: "#d3bb8b",
    model: "opencode, GLM 5.3",
    now: "Waiting for your answer",
    busy: true,
    lines: [
      { kind: "you", text: "Set up a tester for the shop project. It needs the pdf-tools skill." },
      { kind: "reply", text: "I'll create qa with a tester role, then give it the skill." },
      { kind: "ask", text: "Give qa access to the skill pdf-tools?" },
    ],
  },
  {
    name: "sam",
    role: "Backend developer",
    color: "#86b4d8",
    model: "opencode, GLM 5.3",
    now: "Ran cargo test",
    busy: true,
    lines: [
      { kind: "you", text: "Add a /health route with a test." },
      { kind: "tool", text: "Edited src/routes.rs" },
      { kind: "tool", text: "Edited tests/health.rs" },
      { kind: "reply", text: "The route and its test are in place. I'll check the whole test suite too." },
      { kind: "tool", text: "Ran cargo test" },
    ],
  },
  {
    name: "ria",
    role: "Code reviewer",
    color: "#dba08c",
    model: "Claude Code, Sonnet",
    now: "Code reviewer",
    lines: [
      { kind: "you", text: "Review the last commit." },
      { kind: "tool", text: "Ran git show" },
      {
        kind: "reply",
        text: "One problem: the invoice total is rounded per line, so long invoices can be off by a few cents. Round the sum instead.",
      },
    ],
  },
]

const selected = ref("main")
const answer = ref("")
const agent = computed(() => agents.find(({ name }) => name === selected.value) ?? agents[0])
const statusOf = ({ name, now }: Agent) =>
  name === "main" && answer.value ? "Manages the others" : now
const isBusy = ({ name, busy }: Agent) => busy && !(name === "main" && answer.value)
</script>

<template>
  <figure class="preview">
    <div class="window">
      <div class="agents" role="group" aria-label="Example agents">
        <button
          v-for="item in agents"
          :key="item.name"
          type="button"
          :aria-pressed="item.name === selected"
          @click="selected = item.name"
        >
          <span class="avatar" :style="{ '--color': item.color }" aria-hidden="true">
            {{ item.name[0] }}
          </span>
          <span class="label">
            <b>{{ item.name }}</b>
            <small :class="{ busy: isBusy(item) }">{{ statusOf(item) }}</small>
          </span>
        </button>
      </div>
      <div class="chat" aria-live="polite">
        <header>
          <b>{{ agent.name }}</b>
          <small>{{ agent.role }}, {{ agent.model }}</small>
        </header>
        <template v-for="line in agent.lines" :key="line.text">
          <p v-if="line.kind !== 'ask'" :class="line.kind">{{ line.text }}</p>
          <div v-else class="ask">
            <p>{{ line.text }}</p>
            <div v-if="!answer" class="buttons">
              <button type="button" class="confirm" @click="answer = 'Confirmed'">Confirm</button>
              <button type="button" @click="answer = 'Declined'">Cancel</button>
            </div>
            <small v-else>{{ answer }}</small>
          </div>
        </template>
        <p v-if="agent.name === 'main' && answer" class="reply">
          {{
            answer === "Confirmed"
              ? "Done. qa is ready and can use pdf-tools."
              : "Okay. qa is ready, without the skill."
          }}
        </p>
      </div>
    </div>
    <figcaption>An example. Choose an agent, or answer main.</figcaption>
  </figure>
</template>

<style scoped>
.preview {
  margin: 0;
}
.window {
  display: grid;
  grid-template-columns: 236px minmax(0, 1fr);
  gap: 10px;
  padding: 10px;
  border-radius: 26px;
  background: var(--raised);
  color: var(--ink);
  font-size: 15px;
  line-height: 1.55;
}
.agents {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 8px 0;
}
.agents button {
  display: flex;
  align-items: center;
  gap: 11px;
  min-height: 56px;
  padding: 8px 10px;
  border-radius: 14px;
  text-align: left;
}
.agents button:hover,
.agents button[aria-pressed="true"] {
  background: var(--panel);
}
.label {
  min-width: 0;
}
.label b,
.label small {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
small {
  font-size: 13px;
  color: var(--quiet);
}
small.busy {
  color: var(--accent);
}
.avatar {
  display: grid;
  flex: none;
  place-items: center;
  width: 36px;
  height: 36px;
  border-radius: 12px;
  background: color-mix(in oklab, var(--color) var(--tint), var(--panel));
  color: color-mix(in oklab, var(--color) var(--letter), var(--ink));
  font-weight: 600;
  text-transform: uppercase;
}
.chat {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 14px;
  min-height: 400px;
  padding: 18px 24px 28px;
  border-radius: 18px;
  background: var(--panel);
}
header b,
header small {
  display: block;
}
.you {
  align-self: flex-end;
  max-width: 82%;
  padding: 9px 16px;
  border-radius: 18px;
  background: var(--raised);
}
.reply {
  max-width: 60ch;
}
.tool {
  color: var(--quiet);
  font-family: var(--vp-font-family-mono);
  font-size: 13px;
}
.ask {
  display: grid;
  gap: 12px;
  width: 100%;
  padding: 16px 18px;
  border-radius: 14px;
  background: var(--raised);
}
.ask p {
  font-weight: 500;
}
.buttons {
  display: flex;
  gap: 10px;
}
.buttons button {
  min-height: 44px;
  padding: 0 18px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--panel);
  font-size: 14px;
  font-weight: 500;
}
.buttons .confirm {
  border-color: transparent;
  background: var(--accent);
  color: var(--on-accent);
}
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
figcaption {
  padding: 10px 12px 0;
  color: var(--quiet);
  font-size: 13px;
}
@media (max-width: 720px) {
  .window {
    grid-template-columns: minmax(0, 1fr);
  }
  .agents {
    flex-direction: row;
    padding: 0;
  }
  .agents button {
    flex: 1;
    min-width: 0;
    justify-content: center;
    gap: 8px;
    padding: 8px 4px;
  }
  .label small {
    display: none;
  }
  .chat {
    min-height: 380px;
    padding: 16px 16px 22px;
  }
}
</style>
