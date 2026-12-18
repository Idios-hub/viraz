# Branching Strategy

## One integration branch: main

Viraz uses main as the only active integration and stable branch. Every pull request that changes the product or its documentation targets main. There is no develop-stage merge in the normal workflow.

## GIX flow

| Branch kind | Starts from | Finishes into | Tag support |
|---|---|---|---|
| feature/* | main | main | No |
| bugfix/* | main | main | No |
| hotfix/* | main | main | Yes |
| release/* | main | main | Yes |

GIX enforces these defaults through .gix/config. The finish command merges the topic branch into main and removes the topic branch when the configured delete-on-finish behavior applies.

Typical workflow:

    gix feature start cross-platform-audio
    # make focused commits
    gix feature finish cross-platform-audio

For urgent fixes:

    gix hotfix start security-fix
    # make and verify the fix
    gix hotfix finish security-fix --tag vX.Y.Z

Use ordinary Git commits on topic branches. GIX manages branch creation and configured merges; it does not replace Git or GitHub pull-request review.

## The legacy develop branch

The existing develop branch is retained to preserve its history and references. It is retired from active development:

- Do not create pull requests with develop as the base.
- Do not merge feature, bugfix, hotfix, or release branches into develop.
- Do not use develop as a source for new topic branches.
- Do not enable autosync into develop.

The one-time promotion from develop to main has been completed in [PR #24](https://github.com/m-mdy-m/viraz/pull/24). Future work goes directly to main.

## Verification

Run the read-only GIX commands:

    gix config list
    gix list --tree
    gix doctor

The configuration must show main as the parent and sole merge target for every topic kind. develop must not appear as any topic kind's parent or merge_into target.
