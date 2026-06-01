# Rust Task Management API

A RESTful task management API built with [Axum](https://github.com/tokio-rs/axum), recreated from NestJS and FastAPI versions for comparison.

## Features

- **Auth** — User signup/signin with JWT tokens
- **Task CRUD** — Create, read, update, delete tasks
- **Ownership** — Users can only see/manage their own tasks
- **Validation** — Request validation with regex + manual checks
- **PostgreSQL** — SQLx with compile-time checked queries

## Stack

- **Framework:** Axum 0.7
- **Language:** Rust
- **Database:** PostgreSQL via SQLx
- **Auth:** jsonwebtoken (JWT) + bcrypt
- **Validation:** regex + manual
- **Testing:** `#[tokio::test]` + reqwest (E2E)

## Getting Started

### Prerequisites

- Rust 1.75+
- PostgreSQL (or Docker)

### Setup

```bash
# Set up environment
# Edit .env.stage.dev as needed

# Create the database
createdb task-management

# Start the server
STAGE=dev cargo run
```

### Environment Variables

See `.env.stage.dev` for all required vars.

## API Endpoints

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| POST | `/auth/signup` | No | Create a user |
| POST | `/auth/signin` | No | Sign in, returns JWT |
| GET | `/tasks` | Yes | List own tasks |
| GET | `/tasks/:id` | Yes | Get task by ID |
| POST | `/tasks` | Yes | Create a task |
| PATCH | `/tasks/:id/status` | Yes | Update task status |
| DELETE | `/tasks/:id` | Yes | Delete a task |

## Testing

```bash
# Create test database (one time)
createdb task-management-test

# Run E2E tests (single-threaded to avoid DB conflicts)
STAGE=test cargo test --test e2e -- --test-threads=1
```
