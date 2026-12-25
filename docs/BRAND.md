# Brand

Agent Hub is a free, open-source product of **The SoftPulze** (<https://github.com/thesoftpulze>). Every place Agent Hub appears says so, the same way.

## Names

- The maker is always written **The SoftPulze**: capital T, S and P, no space in SoftPulze.
- The product is **Agent Hub** in prose, and `agent-hub` for the repository, image and binary.

## Credit line

Use one of these, word for word:

- Short: "A free and open-source product of The SoftPulze"
- With the licence: "Free and open source under the MIT licence, by The SoftPulze"
- Version line: "Agent Hub X.Y.Z by The SoftPulze"

## Marks

| File | Use |
|---|---|
| `brand/thesoftpulze-mark.svg` | The SoftPulze mark, shared with other SoftPulze products |
| `frontend/public/favicon.svg` | The Agent Hub mark |

Copies of The SoftPulze mark live in `site/public/brand/` and `frontend/public/brand/`, because each build only ships its own `public/` folder. Change all three together.

## Where the credit appears

| Place | What it shows |
|---|---|
| README | Header with the mark and credit line, and "About The SoftPulze" |
| LICENSE | The copyright holder |
| `Cargo.toml`, `package.json` | `authors` / `author`, homepage and repository |
| Docker image | OCI labels (`vendor`, `authors`, `description`) and the multi-arch index annotations |
| GitHub releases | A closing line in the release notes |
| Website | Footer of the landing page and of every docs page, `author` and `og:site_name` |
| App | Settings → About, and under the sign-in form |
| `agent-hub --version`, `agentctl --version` | The version line |
| CONTRIBUTING.md, SECURITY.md, issue forms | The project named as The SoftPulze's |

New docs pages, packages or release channels add the credit in the same way.
