# Paper screens

Paper file: `noir-launcher` (id `01M9K9SZF2Q5WWD6P8DSZHFSXK`).

| route | artboard | Paper file id | slug | exported | mock data |
|---|---|---|---|---|---|
| launcher, query `co` | noir-launcher / Results | 01M9K9SZF2Q5WWD6P8DSZHFSXK | results | yes (`paper/results.png`, tokens, blocks) | yes (real installed apps, scripts from the author's dotfiles) |
| launcher, calculator | noir-launcher / Calculator | 01M9K9SZF2Q5WWD6P8DSZHFSXK | calculator | yes | yes |
| launcher, empty | noir-launcher / Empty | 01M9K9SZF2Q5WWD6P8DSZHFSXK | empty | yes | no |

Each artboard stacks three layers: a mock desktop with three terminal windows (real command output from this project), a `Backdrop` layer (`--color-background` at 50% with `backdrop-filter: blur(12px)`, the F8 scrim) and the launcher box on top. The blur value is a Paper estimate; the real value is open question Q6 in the PRD.
