import { defineConfig } from "vitepress"

const repository = "https://github.com/thesoftpulze/agent-hub"

export default defineConfig({
  title: "Agent Hub",
  description: "Run your own team of AI agents, side by side, on your own server.",
  lang: "en",
  base: "/agent-hub/",
  cleanUrls: true,
  ignoreDeadLinks: "localhostLinks",
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: "/agent-hub/favicon.svg" }],
    ["meta", { name: "author", content: "The SoftPulze" }],
    ["meta", { property: "og:site_name", content: "Agent Hub by The SoftPulze" }],
  ],
  sitemap: { hostname: "https://thesoftpulze.github.io/agent-hub/" },
  themeConfig: {
    logo: "/favicon.svg",
    nav: [
      { text: "Docs", link: "/guide/getting-started", activeMatch: "/guide/" },
      { text: "Releases", link: `${repository}/releases` },
    ],
    sidebar: [
      {
        text: "Set up",
        items: [
          { text: "Getting started", link: "/guide/getting-started" },
          { text: "Install without Docker", link: "/guide/install" },
          { text: "Put it on a server", link: "/guide/server" },
          { text: "Update and back up", link: "/guide/maintenance" },
        ],
      },
      {
        text: "Use it",
        items: [
          { text: "Agents", link: "/guide/agents" },
          { text: "The main agent", link: "/guide/main-agent" },
          { text: "Runtimes and models", link: "/guide/runtimes" },
          { text: "Skills and MCP servers", link: "/guide/skills-and-mcp" },
          { text: "Terminal commands", link: "/guide/terminal" },
        ],
      },
      { text: "Security", link: "/guide/security" },
      { text: "Contributing", link: "/guide/contributing" },
    ],
    socialLinks: [{ icon: "github", link: repository }],
    editLink: {
      pattern: `${repository}/edit/main/site/:path`,
      text: "Suggest a change to this page",
    },
    footer: {
      message: "Free and open source under the MIT licence",
      copyright: 'A product of <a href="https://github.com/thesoftpulze">The SoftPulze</a>',
    },
    search: { provider: "local" },
    outline: "deep",
  },
})
