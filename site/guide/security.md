# Security

Agents can run commands. Treat the password like one for the server itself.

## Signing in

- There is one password. Only a hash of it is stored.
- You stay signed in for 30 days per browser. Changing the password signs out all of them.
- Each address gets 5 attempts per minute.
- Other websites can't send requests to your hub.

## What agents can reach

- The container runs as a normal user without extra privileges. Agents can't reach files on the rest of your server, but they can use its network.
- **Inside the container there is no wall between agents.** An agent with a shell can read other agents' files, runtime sign-ins and the keys in `.env`.
- A project's own agent settings apply, including hooks. Only use folders you trust as a workspace.

So give the hub keys limited to what your agents need, not your personal ones.

**Without Docker** there is no container at all: agents with a shell can reach everything your user account can. Use a separate user for Agent Hub if you install it that way.

## Update checks

**Settings** asks GitHub for the latest release at most once a day. The request carries nothing about you or your agents. `AGENT_HUB_UPDATE_CHECK=off` turns it off.
