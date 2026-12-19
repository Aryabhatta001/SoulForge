# Rehan | Studio and verification

Open Project/studio/index.html in a browser. Select Greeting_Workspace/artifacts/job-greeting/draft/contract.json. The viewer already displays expected stdout. Your task is to cover the real greeting fixture in Project/verification/studio.cjs.

Use the supplied contract as the test input and keep the expected text independent. Check that the displayed value includes the greeting and its trailing newline, shown as \n. Check the evidence points to line 6 of the Python fixture. Keep the regression runnable from a clean checkout by including the test fixture in your change.

From Project run: node verification/studio.cjs

Send Akshay the test, fixture and result. If the check exposes a display bug, include the viewer fix.
