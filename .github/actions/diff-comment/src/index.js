import * as core from "@actions/core";
import * as github from "@actions/github";
import * as exec from "@actions/exec";

async function run() {
    try {
        // 1 - get inputs
        const repoOwner = core.getInput("repo-owner");
        const repoName = core.getInput("repo-name");
        const prNumber = core.getInput("pr-number");

        // 2 - GitHub token
        const github_token = process.env.GITHUB_TOKEN;

        const octokit = github.getOctokit(github_token);

        // 3. Get diffs
        console.log(`Getting diffs`);
        let diffOutput = '';
        const options = {
            listeners: {
                stdout: (data) => {
                    diffOutput += data.toString();
                },
            },
        };
        await exec.exec('git', ['diff'], options);

        // 4. Parse the diff
        const parsedDiff = parseDiff(diffOutput);

        // 5. Post suggestions to the PR
        const pr = await octokit.rest.pulls.get({
            owner: repoOwner,
            repo: repoName,
            pull_number: prNumber
        })
        const headSha = pr.data.head.sha;
        console.log(`Head sha is : ${headSha}`)
        console.log(`Posting suggestions to PR #${prNumber}...`);
        for (const filePath in parsedDiff) {
            let comments = [];
            let fileChanges = parsedDiff[filePath];
            if(fileChanges.length > 0){
                let index = 1;
                let startLine = fileChanges[0].line;
                let line = startLine;
                let type = fileChanges[0].type;
                let last_type = type;
                let contentArr = type === "add" ?  [fileChanges[0].content] : [];
                if( fileChanges.length == 1){
                    comments.push({
                        "line": line,
                        "body": contentArr.join("\n")
                    })
                } else {
                    while(index < fileChanges.length){
                        type = fileChanges[index].type
                        if (type === "delete") {
                            if (last_type === "add"){
                                comments.push({
                                    "startLine": startLine !== line ? startLine : null,
                                    "line": line,
                                    "body": contentArr.join("\n")
                                })
                                startLine = fileChanges[index].line;
                                line = startLine;
                                contentArr = [];
                            } else {
                                line++;
                            }
                        } else {
                            contentArr.push(fileChanges[index].content);
                        }
                        last_type = type;
                        index++;
                        if (index == fileChanges.length){
                            comments.push({
                                "startLine": startLine !== line ? startLine : null,
                                "line": line,
                                "body": contentArr.join("\n")
                            })
                        }
                    }
                }
            }
            for (const comment of comments) {
                const body = (comment.body.length > 0) ? `\`\`\`suggestion\n${comment.body}\n\`\`\`` : "\`\`\`suggestion\n\`\`\`";
                const suggestion = {
                    owner: repoOwner,
                    repo: repoName,
                    pull_number: prNumber,
                    body,
                    commit_id: headSha,
                    path: filePath,
                    start_line: comment.startLine,
                    line: comment.line,
                }
                console.log(`Posting suggestion: ${JSON.stringify(suggestion)}`)
                await octokit.rest.pulls.createReviewComment(suggestion);
                console.log(`Posted suggestion for ${filePath} at line ${comment.line}.`);
            }
        }
    } catch (error) {
        core.setFailed(error.message);
    }
}

function parseDiff(diffContent) {
    const changes = {};
    let currentFile = null;
    let currentLine = null;

    const lines = diffContent.split('\n');
    for (const line of lines) {
        if (line.startsWith('--- a/')) {
            currentFile = line.substring(6);
        } else if (line.startsWith('+++ b/')) {
            // The `---` and `+++` lines are paired, so we'll just track the `b` file
            currentFile = line.substring(6);
            changes[currentFile] = changes[currentFile] || [];
        } else if (line.startsWith('@@')) {
            const parts = line.split(' ');
            // Example: @@ -1,7 +1,7 @@
            const newLineInfo = parts[2].substring(1).split(',');
            currentLine = parseInt(newLineInfo[0], 10);
        } else if (line.startsWith('+') && !line.startsWith('+++')) {
            changes[currentFile].push({
                line: currentLine,
                content: line.substring(1),
                type: "add"
            });
        } else if (line.startsWith('-') && !line.startsWith('---')) {
            changes[currentFile].push({
                line: currentLine,
                content: null,
                type: "delete"});
            currentLine++;
        } else {
            // Increment line for context lines
            currentLine++;
        }
    }

    return changes;
}

run();