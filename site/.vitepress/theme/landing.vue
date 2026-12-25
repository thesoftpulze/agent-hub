<script setup lang="ts">
import { withBase } from "vitepress"
import Maker from "./maker.vue"
import Preview from "./preview.vue"

const repository = "https://github.com/thesoftpulze/agent-hub"
const start = withBase("/guide/getting-started")

const reasons = [
  {
    title: "Give every job its own agent",
    text: "Each agent has its own role, instructions, folder and conversation. They work at the same time without mixing things up.",
    link: "/guide/agents",
    more: "How agents work",
  },
  {
    title: "Choose the model per agent",
    text: "Use opencode with the provider you like, or Claude Code with your Claude subscription. Put a strong model on hard work and a cheap one on the rest.",
    link: "/guide/runtimes",
    more: "Runtimes and models",
  },
  {
    title: "Share tools, not access",
    text: "Set up a skill or MCP server once. Agents only see the ones you gave them.",
    link: "/guide/skills-and-mcp",
    more: "Skills and MCP servers",
  },
  {
    title: "Stay in charge",
    text: "A main agent can run the team for you. It stops and asks before it deletes an agent or gives one new access.",
    link: "/guide/main-agent",
    more: "The main agent",
  },
]
</script>

<template>
  <div class="landing">
    <header class="top">
      <a class="brand" :href="withBase('/')">
        <img :src="withBase('/favicon.svg')" alt="" width="30" height="30" />
        Agent Hub
      </a>
      <nav aria-label="Main">
        <a :href="start">Docs</a>
        <a :href="repository">GitHub</a>
      </nav>
    </header>

    <main>
      <section class="hero">
        <div class="pitch">
          <h1>Run your own team of AI agents</h1>
          <p>
            Create agents with their own role and model, and chat with each one from your browser.
            Agent Hub is free, open source and runs on your own server.
          </p>
          <div class="actions">
            <a class="primary" :href="start">Get started</a>
            <a :href="repository">View on GitHub</a>
          </div>
        </div>
        <Preview />
      </section>

      <section class="reasons">
        <article v-for="reason in reasons" :key="reason.title">
          <h2>{{ reason.title }}</h2>
          <div>
            <p>{{ reason.text }}</p>
            <a :href="withBase(reason.link)">{{ reason.more }}</a>
          </div>
        </article>
      </section>

      <section class="start">
        <div>
          <h2>Start it with Docker</h2>
          <p>
            Save the
            <a :href="start">compose file</a>, start the hub and set a password. Then sign in to
            opencode or Claude Code and create your first agent.
          </p>
          <p>
            Agent Hub is young and made for one person per hub. Agents can run commands, so read
            <a :href="withBase('/guide/security')">what they can reach</a> first.
          </p>
        </div>
        <pre tabindex="0"><code>docker compose up --detach
docker compose exec hub agent-hub password</code></pre>
      </section>
    </main>

    <footer>
      <Maker />
      <a :href="`${repository}/blob/main/LICENSE`">MIT licence</a>
      <a :href="`${repository}/releases`">Releases</a>
      <a :href="`${repository}/issues`">Report a problem</a>
    </footer>
  </div>
</template>

<style scoped>
.landing {
  --gutter: max(5vw, 18px);
  min-height: 100vh;
  background: var(--ground);
  color: var(--ink);
  font-size: 17px;
  line-height: 1.6;
}
.top,
main > section,
footer {
  max-width: 1240px;
  margin-inline: auto;
  padding-inline: var(--gutter);
}
.top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-block: 18px;
}
.brand,
nav {
  display: flex;
  align-items: center;
  gap: 11px;
}
.brand {
  font-weight: 600;
}
nav a {
  display: grid;
  place-items: center;
  min-height: 44px;
  padding-inline: 10px;
}
nav a:hover,
footer a:hover {
  color: var(--accent);
}
.hero {
  display: grid;
  gap: clamp(32px, 4vw, 52px);
  padding-block: clamp(28px, 5vw, 64px) clamp(48px, 7vw, 96px);
}
.pitch {
  display: grid;
  grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
  gap: 20px 48px;
  align-items: end;
}
h1 {
  grid-row: span 2;
  max-width: 12ch;
  font-size: clamp(40px, 6.4vw, 76px);
  font-weight: 600;
  line-height: 1.02;
  letter-spacing: -0.035em;
}
.pitch p {
  color: var(--quiet);
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
.actions a {
  display: grid;
  place-items: center;
  min-height: 48px;
  padding-inline: 22px;
  border-radius: 14px;
  background: var(--raised);
  font-weight: 500;
}
.actions .primary {
  background: var(--accent);
  color: var(--on-accent);
}
.actions a:hover {
  opacity: 0.88;
}
.reasons article {
  display: grid;
  grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
  gap: 10px 48px;
  padding-block: 30px;
  border-top: 1px solid var(--line);
}
h2 {
  max-width: 20ch;
  font-size: clamp(24px, 2.6vw, 32px);
  font-weight: 600;
  line-height: 1.15;
  letter-spacing: -0.02em;
}
article p {
  margin-bottom: 10px;
}
article a,
.start p a {
  color: var(--accent);
  font-weight: 500;
  text-decoration: underline;
  text-decoration-thickness: 1px;
  text-underline-offset: 4px;
}
.start {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 28px 48px;
  align-items: center;
  padding-block: clamp(48px, 7vw, 96px);
}
.start p {
  margin-top: 14px;
}
pre {
  overflow-x: auto;
  padding: 26px 28px;
  border-radius: 18px;
  background: var(--panel);
  font-family: var(--vp-font-family-mono);
  font-size: 14.5px;
  line-height: 2;
}
footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 26px;
  padding-block: 26px 40px;
  color: var(--quiet);
  font-size: 15px;
}
a:focus-visible,
pre:focus-visible {
  border-radius: 6px;
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}
@media (max-width: 800px) {
  .pitch,
  .reasons article,
  .start {
    grid-template-columns: minmax(0, 1fr);
  }
  pre {
    padding: 18px;
    font-size: 13px;
  }
}
</style>
