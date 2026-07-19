use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[wstd_axum::http_server]
fn main() -> Router {
    Router::new()
        .route("/tasks", get(list_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).put(update_task).delete(delete_task),
        )
        .fallback(not_found)
}

#[derive(Serialize, Clone)]
struct Task {
    id: String,
    title: String,
    done: bool,
}

async fn list_tasks() -> Json<Vec<Task>> {
    Json(vec![Task {
        id: "1".to_string(),
        title: "example title".to_string(),
        done: false,
    }])
}

async fn get_task(Path(id): Path<String>) -> Result<Json<Task>, (StatusCode, &'static str)> {
    if id == "1" {
        Ok(Json(Task {
            id,
            title: "example title".to_string(),
            done: false,
        }))
    } else {
        Err((StatusCode::NOT_FOUND, "NOT_FOUND\n"))
    }
}

#[derive(Deserialize)]
struct CreateTaskBody {
    title: String,
}

async fn create_task(
    Json(body): Json<CreateTaskBody>,
) -> Result<(StatusCode, Json<Task>), (StatusCode, &'static str)> {
    if body.title.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "title must be not empty\n"));
    }

    let task = Task {
        id: "generated-id".to_string(),
        title: body.title,
        done: false,
    };

    Ok((StatusCode::CREATED, Json(task)))
}

async fn update_task(Path(id): Path<String>) -> Json<Task> {
    Json(Task {
        id,
        title: "example title".to_string(),
        done: true,
    })
}

async fn delete_task(Path(id): Path<String>) -> StatusCode {
    let _ = id;
    StatusCode::OK
}

async fn not_found() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "router not found\n")
}
