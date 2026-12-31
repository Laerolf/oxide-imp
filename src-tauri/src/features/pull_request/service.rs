use std::collections::HashSet;

use octocrab::Octocrab;

use crate::{
    features::pull_request::{domain::PullRequest, examples::pull_request_issues},
    shared::poll::PollAttempt,
};

/// A service for [`PullRequests`][PullRequest].
#[derive(Default)]
pub struct PullRequestService;

impl PullRequestService {
    /// Fetches all the pull-request reviews assigned to the authenticated user.
    pub async fn fetch_assigned_reviews(
        &self,
        github_client: &Octocrab,
    ) -> Result<Vec<PullRequest>, String> {
        let query = "is:pr is:open review-requested:@me archived:false";

        let first_page = github_client
            .search()
            .issues_and_pull_requests(query)
            .per_page(100)
            .send()
            .await.map_err(|error| format!("Failed to fetch the first page of pull-request reviews assigned to the authenticated user [error='{error:?}']"))?;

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

    pub async fn poll_assigned_reviews(
        &self,
        github_client: &Octocrab,
        known_reviews: &[PullRequest],
    ) -> Result<PollAttempt<PullRequest>, String> {
        println!("Polling for newly assigned pull-request reviews...");

        let known_review_ids: HashSet<u64> = known_reviews
            .into_iter()
            .map(|review| *review.id())
            .collect();

        let current_reviews =
            self.fetch_assigned_reviews(github_client)
                .await
                .map_err(|error| {
                    format!(
                        "Failed to poll for newly assigned pull-request reviews [error='{error:?}']"
                    )
                })?;

        let new_reviews: Vec<PullRequest> = current_reviews
            .clone()
            .into_iter()
            .filter(|review| !known_review_ids.contains(review.id()))
            .collect();

        if !new_reviews.is_empty() {
            println!(
                "Polled {} newly assigned pull-request reviews!",
                &new_reviews.len()
            );
        } else {
            println!("Polled no newly assigned pull-request reviews...");
        }

        Ok(PollAttempt {
            all: current_reviews,
            new: new_reviews,
        })
    }
}
