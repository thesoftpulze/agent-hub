# Runtimes and models

A runtime is the program that does an agent's work. You choose a runtime, a provider and a model for each agent, and can mix them freely.

| Runtime | Works with | In the Docker image |
|---|---|---|
| `opencode` | Any provider you sign in to with opencode, such as OpenCode Go or OpenRouter | Yes |
| `claude-code` | A Claude subscription, or an Anthropic API key | Install it once with `install-claude-code` |

**Settings** shows which ones are ready.

Claude Code agents type their replies as they write them. opencode agents show each reply once it is finished.

## OpenRouter

OpenRouter gives you models from many companies with one API key. Create a key at [openrouter.ai/keys](https://openrouter.ai/keys), then connect it and paste the key when asked:

```bash
docker compose exec hub opencode auth login openrouter
```

Reload Agent Hub and choose the runtime `opencode` and the provider **OpenRouter** for an agent. Models whose name ends in `:free` cost nothing but have tighter limits.

You can also put `OPENROUTER_API_KEY` in `.env` and run `docker compose up --detach`. Other providers work the same way: run `opencode auth login` without a name to pick one.

## Claude

Agent Hub runs the official `claude` program, which is how a Claude Pro or Max subscription may be used.

To pay per use instead, put `ANTHROPIC_API_KEY` in `.env` and choose the provider `anthropic-api` for the agent. Agents on the `claude` provider never see that key, so they can't use it by accident.

Claude models are `sonnet`, `opus`, `haiku` and `fable`, always the latest version of each. Your plan decides which ones work.

## Limits

Several agents on one subscription reach its limits sooner. Give simple jobs a smaller model.
