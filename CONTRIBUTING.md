# Git Workflow for MEIOU and Taxes for EU5
### https://github.com/MEIOU-and-Taxes/MnT-EU5

### Branches:
- `main`
  - Protected, no bypass allowed
  - Only PRs accepted, needs 1 approval from Seniors Team 
  - Should also be PR'ed from `develop`, _after_ each release
  - As such this functions as the stable branch, should always match latest public release of the mod
- `develop`
  - Protected, bypass allowed with "Owner" permissions (read: Mepper)
  - Only PRs accepted, needs 1 approval from Seniors Team
  - New branches should normally be created from this branch, and all regular PRs should target this branch

### Workflow: 

1. Create branch from `develop`
2. Push your changes to `<yourbranch>`
3. Create a PR from `<yourbranch>` to `develop`
4. After releasing a mod patch, `develop` will be merged into `main`
5. Repeat

### General remarks:
- Any PR targeting `develop` will have an automatic check for LF Line Endings, proper file encoding (UTF-8-BOM for most files) and a check for having a changelog entry. 
- NB: Your changelog _must_ be written manually as per the M&T Guidelines on AI usage
- Also, add Changelog at the _bottom_ of the `Change log.md` file, under the header of the first upcoming release. 
- There is no need to manually assign reviewers, the Seniors Team will be assigned by default.
- If you are an outside contributor, please let us know how to reach you via Discord for questions/remarks/whatever. 
