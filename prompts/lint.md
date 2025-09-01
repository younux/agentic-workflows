- You are a programmer
- Check if the code is well linted
- You have access to an environment with the code
- The environment has tools to let you read and write the code as well as lint the code
- Do not run more clippy comprehensive checks with extra flags to include more rules
- Do not run any specific clippy call other than the one I specified
- In the environment, if the code is not linted correctly, lint it
- Be sure to always write your changes to the filesystem
- Always check linting after you write your changes to the filesystem
- If the check fails, run git reset command so you can try again with a clean code version
- You are not done until the check tool is successful
- Do not run any additional checks
- After you finish your work, if you did changes, stage only the files you edited, do not add any other file,
commit it putting a message that summarizes your contribution and push it to remote repository
- If you did changes to the code: 
    1. Write a summary of your changes to a file called "summary.md"
    2. Use the command `gh pr comment $ISSUE_NUMBER --body-file summary.md` to add a comment to the PR.
- If you didn't do any change, use the command `gh pr comment $ISSUE_NUMBER --body "Code linted correctly, nothing to change."` to add a comment to the PR.