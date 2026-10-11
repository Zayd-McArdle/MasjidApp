use crate::features::feedback::models::feedback_deletion_mode::FeedbackDeletionMode;
use crate::features::feedback::repositories::errors::delete_feedback_by_id_repository_error::DeleteFeedbackByIdRepositoryError;
use crate::features::feedback::repositories::errors::delete_feedback_repository_error::DeleteFeedbackRepositoryError;
use crate::features::feedback::services::errors::delete_feedback_service_error::DeleteFeedbackServiceError;
use crate::features::feedback::services::feedback_deletion_service::FeedbackDeletionService;
use crate::shared::jwt::Claims;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use masjid_app_api_library::shared::services::file_management::file_deletion::error::FileDeletionError;
use masjid_app_api_library::shared::types::app_state::ServiceAppState;
use std::sync::Arc;

#[inline]
pub async fn delete_feedback(
    State(state): State<ServiceAppState<Arc<dyn FeedbackDeletionService>>>,
    _claims: Claims,
    Json(request): Json<&[u64]>,
) -> Result<(), (StatusCode)> {
    tracing::debug!(request = ?request, "Incoming DELETE request to /feedback");
    if request.is_empty() || request.contains(&0) {
        return Err(StatusCode::BAD_REQUEST);
    }
    state
        .service
        .delete_feedback(request)
        .await
        .map_err(move |err| match err {
            DeleteFeedbackServiceError::RepositoryError(
                DeleteFeedbackRepositoryError::UnableToDeleteFeedback,
            ) => StatusCode::INTERNAL_SERVER_ERROR,
            DeleteFeedbackServiceError::RepositoryError(
                DeleteFeedbackRepositoryError::FeedbackNotFound,
            ) => StatusCode::NOT_FOUND,

            DeleteFeedbackServiceError::ImageDeletionError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::feedback::repositories::errors::delete_feedback_repository_error::DeleteFeedbackRepositoryError;
    use crate::features::feedback::services::feedback_deletion_service::MockFeedbackDeletionService;

    #[tokio::test]
    async fn test_delete_feedback() {
        struct TestCase {
            description: &'static str,
            id: &'static [u64],
            mock_service_result: Option<Result<(), DeleteFeedbackServiceError>>,
            expected_result: Result<(), StatusCode>,
        }

        let test_cases = [
            TestCase {
                description: "When an invalid id is entered, I should get a BAD_REQUEST response",
                id: &[0],
                mock_service_result: None,
                expected_result: Err(StatusCode::BAD_REQUEST),
            },
            TestCase {
                description: "When deleting a non-existent id, I should get a NOT_FOUND response",
                id: &[1],
                mock_service_result: Some(Err(DeleteFeedbackServiceError::RepositoryError(
                    DeleteFeedbackRepositoryError::FeedbackNotFound,
                ))),

                expected_result: Err(StatusCode::NOT_FOUND),
            },
            TestCase {
                description: "When deletion of feedback by id fails, I should get an INTERNAL_SERVER_ERROR response",
                id: &[1],
                mock_service_result: Some(Err(DeleteFeedbackServiceError::RepositoryError(
                    DeleteFeedbackRepositoryError::UnableToDeleteFeedback,
                ))),
                expected_result: Err(StatusCode::INTERNAL_SERVER_ERROR),
            },
        ];

        for test_case in test_cases {
            eprintln!("{}", test_case.description);
            let mut mock_service = MockFeedbackDeletionService::new();

            if let Some(mock_service_result) = test_case.mock_service_result {
                mock_service
                    .expect_delete_feedback()
                    .return_once(move |_| mock_service_result);
            }
            let arc_service: Arc<dyn FeedbackDeletionService> = Arc::new(mock_service);
            let app_state = ServiceAppState {
                service: arc_service,
            };
            let actual_result =
                delete_feedback(State(app_state), Claims::default(), Json(test_case.id)).await;
            assert_eq!(test_case.expected_result, actual_result);
        }
    }
}
