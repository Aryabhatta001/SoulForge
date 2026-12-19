# Rudra (Rudraraj) | Python analysis and translation

Use Project/verification/greeting.py and the corresponding Greeting_Workspace contract as a working reference. Add two small fixtures and regression coverage in Project/verification/test_pipeline.py.

For the supported case, define a function that returns its second string argument followed by its first. Call it with two distinct strings. Assert the exact predicted stdout, newline and evidence line against your fixture. For the unsupported case, use a keyword argument in the call. Confirm the translator rejects it with a line-specific diagnostic and the draft command leaves no completed draft.

From Project run:
~~~powershell
py -3.13 -I verification/test_worker.py
py -3.13 -I verification/test_pipeline.py
~~~

Send Akshay the fixtures, tests and results. Give Rehan the supported contract for a second viewer example.
