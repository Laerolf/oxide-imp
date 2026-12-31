use std::collections::HashSet;

use octocrab::{Octocrab, models::issues::Issue};

use crate::{
    features::pull_request::{domain::PullRequest, examples::pull_request_issues},
    shared::poll::PollAttempt,
};

const ASSIGNED_PULL_REQUEST_REVIEWS_QUERY: &str =
    "is:pr is:open review-requested:@me archived:false";
const OWN_PULL_REQUESTS_QUERY: &str = "is:pr is:open author:@me archived:false";
const ALL_PULL_REQUESTS_QUERY: &str = "is:pr is:open archived:false involves:@me";

/// A service for [`PullRequests`][PullRequest].
#[derive(Default)]
pub struct PullRequestService;

impl PullRequestService {
    async fn fetch_pull_requests(
        &self,
        github_client: &Octocrab,
        query: &str,
    ) -> Result<Vec<PullRequest>, String> {
        let first_page = github_client
            .search()
            .issues_and_pull_requests(query)
            .per_page(100)
            .send()
            .await.map_err(|error| format!("Failed to fetch the first page of pull-requests of an executed query [query='{query}'][error='{error:?}']"))?;

        github_client
            .all_pages::<Issue>(first_page)
            .await
            .map_err(|error| {
                format!(
                    "Failed to get the pull-requests of an executed query [query='{query}'][error='{error}']"
                )
            })?
            .iter()
            .map(PullRequest::try_from)
            .collect::<Result<Vec<PullRequest>, String>>()
    }

    /// Fetches all the pull-request reviews assigned to the authenticated user.
    pub async fn fetch_assigned_reviews(
        &self,
        github_client: &Octocrab,
    ) -> Result<Vec<PullRequest>, String> {
        let assigned_reviews = self.fetch_pull_requests(github_client, ASSIGNED_PULL_REQUEST_REVIEWS_QUERY)
            .await.map_err(|error| format!("Failed to fetch the pull-request reviews assigned to the authenticated user [error='{error:?}']"))?;

        // TODO: Should be deleted!
        pull_request_issues()
            .iter()
            .map(PullRequest::try_from)
            .collect::<Result<Vec<PullRequest>, String>>()
            .map_err(|error| {
                format!("Failed to parse the assigned pull-request reviews [error='{error}']")
            })

        // Ok(
        //     github_client
        //         .all_pages::<Issue>(first_page)
        //         .await
        //         .map_err(|error| format!("Failed to fetch all pull-request reviews assigned to the authenticated user [error='{error:?}']"))?
        //         .iter().map(PullRequest::from)
        //         .collect()
        // )
    }

    /// Fetches all the pull-requests of the authenticated user.
    pub async fn fetch_own_pull_requests(
        &self,
        github_client: &Octocrab,
    ) -> Result<Vec<PullRequest>, String> {
        self.fetch_pull_requests(github_client, OWN_PULL_REQUESTS_QUERY)
            .await.map_err(|error| format!("Failed to fetch the pull-requests of the authenticated user [error='{error:?}']"))
    }

    pub async fn poll_pull_requests(
        &self,
        github_client: &Octocrab,
        known_reviews: &[PullRequest],
        known_own_pull_requests: &[PullRequest],
    ) -> Result<PollAttempt<PullRequest>, String> {
        println!("Polling for new pull-requests...");

        let known_pull_request_ids: HashSet<String> = [known_reviews, known_own_pull_requests]
            .concat()
            .into_iter()
            .map(|pull_request| pull_request.id().to_string())
            .collect();

        let current_pull_requests = self
            .fetch_pull_requests(github_client, ALL_PULL_REQUESTS_QUERY)
            .await
            .map_err(|error| format!("Failed to poll for new pull-requests [error='{error:?}']"))?;

        let current_pull_request_ids: HashSet<String> = current_pull_requests
            .iter()
            .map(|pull_request| pull_request.id().to_string())
            .collect();

        let new_pull_requests: Vec<PullRequest> = current_pull_requests
            .clone()
            .into_iter()
            .filter(|pull_request| !known_pull_request_ids.contains(pull_request.id()))
            .collect();

        let deleted_pull_requests: Vec<PullRequest> = known_own_pull_requests
            .to_vec()
            .into_iter()
            .filter(|pull_request| !current_pull_request_ids.contains(pull_request.id()))
            .collect();

        if !new_pull_requests.is_empty() || !deleted_pull_requests.is_empty() {
            println!(
                "Polled {} new pull-request and {} were deleted!",
                &new_pull_requests.len(),
                &deleted_pull_requests.len()
            );
        } else {
            println!("Polled nothing new...");
        }

        Ok(PollAttempt {
            all: current_pull_requests,
            new: new_pull_requests,
            deleted: deleted_pull_requests,
        })
    }
}
