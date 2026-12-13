# Runtimes and models

A runtime is the program that does an agent's work. You choose a runtime, a provider and a model for each agent, and can mix them freely.

| Runtime | Works with | In the Docker image |
|---|---|---|
| `opencode` | Any provider you sign in to with opencode, such as OpenCode Go or OpenRouter | Yes |
| `claude-code` | A Claude subscription, or an Anthropic API key | Install it once with `install-claude-code` |

**Settings** shows which ones are ready.

## Claude

Agent Hub runs the official `claude` program, which is how a Claude Pro or Max subscription may be used.

To pay per use instead, put `ANTHROPIC_API_KEY` in `.env` and choose the provider `anthropic-api` for the agent. Agents on the `claude` provider never see that key, so they can't use it by accident.

Claude models are `sonnet`, `opus`, `haiku` and `fable`, always the latest version of each. Your plan decides which ones work.

## Limits

Several agents on one subscription reach its limits sooner. Give simple jobs a smaller model.
