# workflow-ai-agent

## Overview
workflow-ai-agent is a sample project to showcase AI-driven agentic CI/CD for code-related tasks automation such as linting, formatting, testing, code review, and development assistance.
The project leverages configurable prompts and integrates with large language models to provide intelligent automation for software projects.

The project uses [opencode](https://opencode.ai/) which is a coding agent in the terminal that can be scripted and called in
a non-interactive way in CI/CD pipelines.


![Alt Format agent](./doc/workflow-agent.drawio.svg)



## Project Structure

- `opencode.json`: Main Opencode agent configuration file specifying agents, their prompts, and the AI model used.
- `prompts/`: Contains prompt templates for each agent:
	- `lint.md`: Linting instructions
	- `format.md`: Formatting instructions
	- `test.md`: Testing instructions
	- `review.md`: Code review instructions
	- `dev.md`: Development assistance instructions
- `AGENTS.md`: General information passed to the agent as a context.
- `src/`: A sample project written in Rust.
- `Cargo.toml`, `Cargo.lock`: Rust package management files.
- `prerequisites/`: Contains infrastructure and setup files (GitHub Actions CloudFormation template).
- `README.md`: Project documentation (this file).
- `.github/`: Contains GitHub workflows.


## How It Works

The project defines several agents in `opencode.json`, each mapped to a specific prompt file. These agents automate tasks by interacting with the codebase using the instructions
defined in their respective prompts. The model specified (e.g., Claude 3 Sonnet via Amazon Bedrock) powers the AI capabilities.

### Example Agents
- **Lint Agent**: Checks code for style and errors using the instructions in `prompts/lint.md`.
- **Format Agent**: Formats code according to the rules in `prompts/format.md`.
- **Test Agent**: Runs and interprets tests using `prompts/test.md`.
- **Review Agent**: Reviews code changes using `prompts/review.md`.
- **Dev Agent**: Assists with development tasks using `prompts/dev.md`.

## Getting Started
1. Deploy [this CloudFormation stack](./prerequisites/github_actions_cfn.yaml) to connect your AWS account to GitHub.
The stack will deploy an [OIDC provider](https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-in-aws) 
and an IAM Role (with permissions to invoke AWS Bedrock models) to allow GitHub Actions to access AWS resources (Bedrock models).

1. Register a [GitHub App](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/registering-a-github-app) to be used as
your CI agent (identity used to act on GitHub resources: add comments, create PRs, push commits). The application needs the following permissions:
    -  Read access to metadata.
    -  Read and write access to code, issues, and pull requests.

1. [Install the created GitHub App](https://docs.github.com/en/apps/using-github-apps/installing-your-own-github-app) in your repository.

1. Add the following [GitHub Actions secrets to your repository](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets):
    - `CI_AGENT_APP_ID`: ID of the GitHub App created above.
    - `CI_AGENT_APP_INSTALLATION_ID`: Installation ID of the GitHub App created above.
    - `CI_AGENT_APP_NAME`: Name of the GitHub App created above.
    - `CI_AGENT_APP_PRIVATE_KEY`: Private Key of the GitHub App created above.
    - `GH_ACTIONS_AWS_IAM_ROLE_ARN`: ARN of the AWS IAM role (created above) to be assumed by the workflow in order to access AWS Bedrock AI models.

1. Update the region environment variable `aws_region` in [the agent workflow](./.github/workflows/agent.yaml) to the region you are using
to access Amazon Bedrock

1. Update the model in [opencode configuration](./opencode.json) to match the id of the Amazon Bedrock model you want to use.


### Use Lint agent

Lint agent can be used `inside a Pull Request` by commenting `/lint`.

![Alt Lint agent](./doc/lint.png)

This will trigger a workflow that will check the linting of the code in the pull request and perform changes
to comply with linting rules defined in the project and prompt.

### Use Format agent

Format agent can be used `inside a Pull Request` by commenting `/format`.

![Alt Format agent](./doc/format.png)

This will trigger a workflow that will check the formatting of the code in the pull request and perform changes
to comply with formatting rules defined in the project and prompt.

### Use Test agent

Test agent can be used `inside a Pull Request` by commenting `/test`.

![Alt Test agent](./doc/test.png)

This will trigger a workflow that will check the code of the pull request to add any missing test cases,
it will also make sure that all existing tests pass successfully.

### Use Review agent

Review agent can be used `inside a Pull Request` by commenting `/review`.

![Alt Review agent](./doc/review.png)

This will trigger a workflow that will check the pull request diffs to see if the pull request implements
what it describes in its description. It will decide if it is ready to merge based on the criteria defined 
in the prompt. It will also suggest mandatory or optional improvements if there are any.

### Use Development agent

Development agent can be used `inside an Issue` by commenting `/dev`.

![Alt Development agent](./doc/dev.png)

This will trigger a workflow that will check the issue description and create a new pull request that implements
changes to satisfy the description of the issue. This is very interesting when the issue describes a new feature
request. 
