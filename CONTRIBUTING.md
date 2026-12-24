# Contributing

The project is in its planning phase. Issues with ideas and corrections to the documents are welcome. Outside code is not accepted until the owner decides on a contribution policy.

## How a change is made

1. Read [AGENTS.md](AGENTS.md) and the document for the area you are changing.
2. Work on a branch named `feat/…`, `fix/…` or `docs/…`.
3. Keep one purpose per pull request.
4. Add tests with the change. A bug fix starts with a test that fails.
5. Update the documents and [CHANGELOG.md](CHANGELOG.md) in the same pull request.
6. Say in the pull request what you ran, on which operating system, and what you could not test.

Changes to the safety rules, the matching rules or anything that runs with administrator rights need the owner's review. The list of those files is in [docs/05-SAFETY-MODEL.md](docs/05-SAFETY-MODEL.md#protected-code).

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/): `feat(leftovers): …`, `fix(safety): …`, `docs: …`.
