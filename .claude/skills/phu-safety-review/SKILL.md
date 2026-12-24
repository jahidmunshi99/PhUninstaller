---
name: phu-safety-review
description: Use when changing PhUninstaller code that removes, moves, restores or permanently deletes anything, runs an uninstaller, writes the journal, or runs with administrator rights.
---

# Safety review

A mistake here can destroy a user's files. Read `docs/05-SAFETY-MODEL.md` completely before changing the code.

## Questions, answered in writing in the pull request

1. Which rules S-01 to S-11 does the change touch?
2. Where is the safety check, and does it run again just before the action, in the process that acts?
3. What happens if the target became a link or another folder after the review?
4. Can the interface or a file send a path, key or command that the engine did not create?
5. What happens if the system cannot recycle the item? The only right answer: it stays, and the user is told.
6. Is the journal line on disk before the action?
7. What does the user see if the power fails at each step?
8. Can it be put back? If not, does the review screen say so before the click?
9. With administrator rights: is it a fixed operation of the helper, and is the request hash checked?

## Tests that must exist

- One refused and one similar allowed case for each touched rule.
- Item replaced by a link between review and action.
- Stop after each journal line, then start again.
- Restore with the original place free, taken, and gone.

## Never

- Add an exception to a protected path to make a test or a feature work.
- Fall back to permanent deletion or to a recursive delete.
- Try a new kind of removal for the first time on a computer with real data. Use a virtual machine.

If an answer is "I do not know", the change is not ready.
