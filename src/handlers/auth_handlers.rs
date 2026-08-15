use crate::auth::JwtManager;
use crate::models::{AuthResponse, Claims, LoginRequest, RegisterRequest, UserResponse};
use actix_web::{post, web, HttpRequest, HttpResponse, Responder};
use bcrypt::{hash, verify};
use serde_json::json;
use sqlx::{Pool, Postgres, Row};

#[post("/auth/register")]
pub async fn register(
    pool: web::Data<Pool<Postgres>>,
    req: web::Json<RegisterRequest>,
) -> impl Responder {
    let password_hash = match hash(&req.password, 12) {
        Ok(h) => h,
        Err(_) => return HttpResponse::InternalServerError().json(json!({"error": "Failed to hash password"})),
    };

    let result = sqlx::query(
        "INSERT INTO users (username, email, password_hash) VALUES ($1, $2, $3) RETURNING id, username, email"
    )
        .bind(&req.username)
        .bind(&req.email)
        .bind(&password_hash)
        .fetch_one(pool.get_ref())
        .await;

    match result {
        Ok(row) => {
            let user_id: i32 = row.get("id");
            let username: String = row.get("username");
            let email: String = row.get("email");

            HttpResponse::Created().json(json!({
                "message": "User registered successfully",
                "user": { "id": user_id, "username": username, "email": email }
            }))
        }
        Err(_) => HttpResponse::BadRequest().json(json!({"error": "User already exists or invalid data"})),
    }
}

#[post("/auth/login")]
pub async fn login(
    pool: web::Data<Pool<Postgres>>,
    req: web::Json<LoginRequest>,
) -> impl Responder {
    let user_result = sqlx::query_as::<_, (i32, String, String, String)>(
        "SELECT id, username, email, password_hash FROM users WHERE email = $1"
    )
        .bind(&req.email)
        .fetch_one(pool.get_ref())
        .await;

    match user_result {
        Ok((user_id, username, email, password_hash)) => {
            if verify(&req.password, &password_hash).unwrap_or(false) {
                let jwt_manager = JwtManager::new();
                let fake_user = crate::models::User {
                    id: user_id,
                    username: username.clone(),
                    email: email.clone(),
                    password_hash: String::new(),
                };

                match jwt_manager.generate_token(&fake_user) {
                    Ok(token) => {
                        let response = AuthResponse {
                            token,
                            user: UserResponse { id: user_id, username, email },
                        };
                        HttpResponse::Ok().json(response)
                    }
                    Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Failed to generate token"})),
                }
            } else {
                HttpResponse::Unauthorized().json(json!({"error": "Invalid credentials"}))
            }
        }
        Err(_) => HttpResponse::Unauthorized().json(json!({"error": "Invalid credentials"})),
    }
}

#[allow(dead_code)]
pub fn extract_claims(req: &HttpRequest) -> Result<Claims, HttpResponse> {
    let auth_header = req.headers().get("Authorization");

    match auth_header {
        Some(header) => {
            let header_value = match header.to_str() {
                Ok(v) => v,
                Err(_) => return Err(HttpResponse::BadRequest().json(json!({"error": "Invalid header"}))),
            };

            let token = if header_value.starts_with("Bearer ") {
                &header_value[7..]
            } else {
                return Err(HttpResponse::BadRequest().json(json!({"error": "Invalid token format"})));
            };

            let jwt_manager = JwtManager::new();
            match jwt_manager.verify_token(token) {
                Ok(claims) => Ok(claims),
                Err(_) => Err(HttpResponse::Unauthorized().json(json!({"error": "Invalid or expired token"}))),
            }
        }
        None => Err(HttpResponse::Unauthorized().json(json!({"error": "Missing authorization header"}))),
    }
}
