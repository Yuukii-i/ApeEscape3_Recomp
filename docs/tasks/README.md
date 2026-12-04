# How to use these tasks (for the user)
Send them to Gemini one at a time, in this order, each in a fresh chat if possible:
  "Read docs/tasks/COMMON.md and docs/tasks/taskN.md, implement it now, write the report as told."
Wait for `=== TASK TN FINISHED ===` before sending the next. Tasks edit shared files, so never run two at once.
Dependencies: 1,2 lamps | 3 glow+rim | 4 object lights | 5 clone tool | 6 water ripples | 7 caustics outside water |
8 fog presets | 9 clouds | 10 time of day | 11 needs 10 | 12 weather (better after 6, 9, 10) | 13 ground trails | 14 reflective ground.
If one reports BLOCKED, skip it and send the next; tell Claude later. Reports land in docs/reports/REPORT_T<n>.md.
Claude reviews each report, builds, and fixes build errors with small follow-up tasks when you are back.
