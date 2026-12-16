# Wave 01 evidence
Base: 5e44633175fe97c7859f6b90be916b2dfc4f06ec (README-only baseline). Repository inspected. Source and six tests authored; local execution NOT_RUN, remote CI PENDING, actual native execution NOT_RUN. No license selection or compatibility certification. Stop after draft PR; do not rerun paid jobs or merge automatically.

## Wave 01 follow-up
GitHub Actions run 49440976254 at 1bd5e7032c0ce4941e6126e1721cfd88d7668af8: Linux and Windows job success, macOS queued when inspected. Six integration tests passed on two hosts. No confirmed failure. See WAVE-02.md for scope and pending gates.

## Wave 02 verified
Run 49441426998 at 06e973291b6039446c1ec9be04f4a0a013813f40: all three CI jobs passed. Logs show 11 Rust integration tests per host and nine Linux Java/C/native differential cases. See WAVE-03.md. Wave 03 pending.

## Wave 03 verified
Run 49441874551 at cd8b76f958a099a1d3b989a27d8bff52a8051a34: 14 Rust integration tests per host and 15 Linux differential checks verified from actual job logs. Wave 04 authored, verification pending. See WAVE-04.md.

## Wave 04 verified
Run 49442424687 at 689ca1585f3fb7dada5291780b674426bd1ffb2f: 18 Rust tests per host and 18 Linux differential checks/groups verified from actual logs. PR #2 merged externally before Wave 05; new wave based on identical main tree. Wave 05 pending. See WAVE-05.md.

## Wave 05 verified
Run 49443259599 at 897a8a9b8152633c21f93603c6c1c4cd151c69eb: 22 Rust tests per host, 21 Linux differential groups, six actual ARM64 native cases. All jobs passed. Wave 06 authored, new CI pending; see WAVE-06.md.

## Wave 06 verified
Run 49445246296 at 37b4c868f0c0af1a0b29e356b6396724b517d96f: 24 Rust tests per host, 26 Linux groups and six ARM64 native cases from actual logs. Wave 07 CI pending; see WAVE-07.md.
