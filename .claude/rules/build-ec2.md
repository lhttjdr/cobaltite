# Building on EC2

- Every cargo build, check, test, clippy and run happens on the EC2 box. Locally only edit files, run cobc, and run Windows test programs that EC2 built (user, 2026-12-26: run only, never compile). Local builds filled drive C twice. A hook refuses local cargo (`.claude/hooks/guard.mjs`).
- How to run something there: skill `ec2`. How a round is planned, started and closed: skill `ec2-round`.
- One Spot box for everything, sessions and merge tests alike. Only the PM starts, stops or destroys it.
- Starting it costs money: ask the user first, each time, with the expected hours and cost. This also applies when it stopped at its time limit or Spot reclaimed it. (12-15 to 12-21 cost about $960, mostly idle boxes on demand.)
- Start it only when a round of tests is due; stop it as soon as the batch is done. It stops itself after about 8 idle minutes and at most 3 hours after each start. Stopped it costs only its 100 GB disk, about $9.6 a month.
- Bill: `aws ce get-cost-and-usage`, when asked.
