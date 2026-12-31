use octocrab::models::issues::Issue;
use serde_json::{Value, json};

fn mock_user(owner: &str) -> Value {
    json!({
        "login": owner,
        "id": 1,
        "node_id": "MDQ6VXNlcjE=",
        "avatar_url": "https://githubusercontent.com",
        "gravatar_id": "",
        "url": format!("https://github.com{owner}"),
        "html_url": format!("https://github.com/{owner}"),
        "followers_url": format!("https://github.com{owner}/followers"),
        "following_url": format!("https://github.com{owner}/following{{/other_user}}"),
        "gists_url": format!("https://github.com{owner}/gists{{/gist_id}}"),
        "starred_url": format!("https://github.com{owner}/starred{{/owner}}{{/repo}}"),
        "subscriptions_url": format!("https://github.com{owner}/subscriptions"),
        "organizations_url": format!("https://github.com{owner}/orgs"),
        "repos_url": format!("https://github.com{owner}/repos"),
        "events_url": format!("https://github.com{owner}/events{{/privacy}}"),
        "received_events_url": format!("https://github.com{owner}/received_events"),
        "type": "User",
        "site_admin": false
    })
}

fn mock_issue(owner: &str, repo: &str, number: u64) -> Issue {
    let base_repo_url = format!("https://api.github.com/repos/{owner}/{repo}");
    let base_html_url = format!("https://github.com/{owner}/{repo}");

    let user = mock_user(owner);

    serde_json::from_value(json!({
        "id": number,
        "node_id": format!("MDU6SXNzdWU{number}"),
        "url": format!("{base_repo_url}/issues/{number}"),
        "repository_url": base_repo_url,
        "labels_url": format!("{base_repo_url}/issues/{number}/labels{{/name}}"),
        "comments_url": format!("{base_repo_url}/issues/{number}/comments"),
        "events_url": format!("{base_repo_url}/issues/{number}/events"),
        "html_url": format!("{base_html_url}/issues/{number}"),
        "number": number,
        "state": "open",
        "title": format!("PR #{number}"),
        "user": user,
        "labels": [],
        "assignees": [],
        "locked": false,
        "comments": 0,
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z",
        "author_association": "OWNER",
        "pull_request": {
            "url": format!("{base_repo_url}/pulls/{number}"),
            "html_url": format!("{base_html_url}/pull/{number}"),
            "diff_url": format!("{base_html_url}/pull/{number}.diff"),
            "patch_url": format!("{base_html_url}/pull/{number}.patch")
        }
    }))
    .expect("valid mock PR Issue JSON")
}

pub fn pull_request_issues() -> Vec<Issue> {
    (1..=10)
        .map(|number| {
            let repo = if number % 2 == 0 { "heaven" } else { "hell" };
            mock_issue("Laerolf", repo, number)
        })
        .collect()
}
