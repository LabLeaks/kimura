# Task-Environment Filesystem Permissions Spike

This note captures a narrow local spike on whether ordinary macOS filesystem permissions or file flags can help enforce task-environment behavior outside an open `do` or try.

## Why This Matters

Watcher rollback is the main enforcement boundary, but it is after-the-fact.

If filesystem permissions can make accidental writes or reads fail immediately, that may improve:
- human feedback
- agent feedback
- accidental drift resistance

The question is not whether permissions can be a perfect security boundary.
The question is whether they are useful supporting friction.

## Local Spike

Platform:
- macOS

Location:
- disposable directories under `/tmp`

## Results

### 1. Plain mode bits work for immediate feedback

Observed behavior:
- directory `555` plus file `444` blocked:
  - append
  - create
  - rename
- reads still worked
- the same user could immediately `chmod` the directory and file back, then write successfully

Conclusion:
- good for accidental-write friction
- not a hard boundary against a same-user actor

### 2. Plain mode bits can also block reads

Observed behavior:
- file mode `000` blocked `cat`
- directory mode `000` blocked both `ls` and access to nested files
- the same user could immediately `chmod` the file or directory back and resume access

Conclusion:
- read restriction is operationally possible
- but same-user reversal is trivial
- aggressive read restriction would also interfere with review, indexing, and ordinary tooling

### 3. ACL deny rules were not a breakthrough

Observed behavior:
- an ACL deny entry successfully blocked append/write
- the same user could clear the ACL with `chmod -N`

Conclusion:
- ACLs did not change the same-user trust story in a meaningful way

### 4. Mutable file flags (`uchg`) are stronger friction but still reversible

Observed behavior:
- `chflags uchg` blocked append and delete immediately with `Operation not permitted`
- directory `uchg` blocked creating a new file
- the same user could clear `uchg` with `chflags nouchg` and continue

Conclusion:
- useful stronger friction than plain mode bits
- still not a same-user security boundary

## Overall Conclusion

Filesystem permissions and mutable file flags are useful as supporting controls, not as the main trust boundary.

They can help:
- make accidental writes fail immediately
- optionally make accidental reads harder
- reduce reliance on rollback as the only feedback mechanism

They do not solve:
- same-user deliberate bypass
- secure actor attribution
- task-environment authorization on their own

So the correct architectural role is:
- watcher + task-environment capability authorization remain primary
- filesystem permissions may be layered on top as UX and accidental-drift friction

## Recommended Follow-On

1. If implemented, prefer starting with read-only task workspaces outside open `do` / `try`.
2. Treat no-read workspaces as optional and experimental because they may interfere with review and tooling.
3. Do not describe permissions or file flags as a hard security boundary when every agent runs as the same user.
