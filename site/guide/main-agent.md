# The main agent

The main agent manages the others. Choose **Set up main** in the sidebar, pick a model, and ask for what you need:

> Create a QA agent named qa and give it the pdf-tools skill.

It can:

- create, change and delete agents
- give them skills and MCP servers, or take them away
- send an agent a message and read its chat

Its only tools are the hub's own. It has no shell and can't open files or websites.

## It asks first

These wait until you choose **Confirm**:

- deleting an agent
- giving access to a skill or an MCP server
- choosing a workspace folder
- replacing an agent's instructions

The hub does the asking, so the model can't skip it. If you stop the turn, the question is withdrawn and nothing changes.
