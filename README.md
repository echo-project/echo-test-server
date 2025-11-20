# Echo Reseed Server

A private I2P network reseed server built with Actix Web and SQLite. This server provides endpoints for routers to obtain static keys, upload router information, and download netDb entries.

## Features

- **Static Key & Signing Key Endpoint**: Routers can retrieve static and signing keys
- **Router Info Upload**: Routers can upload their router information (IP, keys, router-info data)
- **NetDb Download**: Download netDb entries for network discovery
- **Database Storage**: SQLite database to store router information and netDb entries
- **RESTful API**: Clean HTTP API endpoints for all operations

## API Endpoints

### Health Check
```
GET /health
```
Returns server health status.

### Get Keys
```
GET /api/v1/keys
```
Returns static key and signing key for routers.

**Response:**
```json
{
  "static_key": "static_key_placeholder",
  "signing_key": "signing_key_placeholder"
}
```

### Upload Router Info
```
POST /api/v1/router-info
```
Upload router information including IP address, static key, signing key, and optional router-info data.

**Request Body:**
```json
{
  "ip_address": "192.168.1.100",
  "static_key": "base64_encoded_static_key",
  "signing_key": "base64_encoded_signing_key",
  "router_info_data": "optional_router_info_data"
}
```

**Response:**
```json
{
  "status": "created",
  "router_id": "uuid",
  "ip_address": "192.168.1.100"
}
```

### Download NetDb
```
GET /api/v1/netdb
```
Download all netDb entries.

**Response:**
```json
{
  "entries": ["netdb_data_1", "netdb_data_2"],
  "count": 2
}
```

### List Routers
```
GET /api/v1/routers
```
List all registered routers.

**Response:**
```json
{
  "routers": [
    {
      "id": "uuid",
      "ip_address": "192.168.1.100",
      "static_key": "base64_key",
      "signing_key": "base64_key",
      "router_info_data": "data",
      "created_at": "2023-01-01T00:00:00Z",
      "updated_at": "2023-01-01T00:00:00Z"
    }
  ],
  "count": 1
}
```

## Installation & Setup

### Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs/))
- SQLite3

### Building

1. Clone or download this project
2. Build the project:
```bash
cargo build --release
```

### Running

1. Run the server:
```bash
cargo run
```

The server will start on `http://0.0.0.0:8080`

2. For production, run the release binary:
```bash
./target/release/echo-reseed
```

### Database

The server uses SQLite and will automatically create the database file `echo_reseed.db` in the current directory when first run. The database schema is automatically applied via migrations.

## Configuration

### Environment Variables

- `RUST_LOG`: Set log level (default: `info`)
  - Example: `RUST_LOG=debug cargo run`

### Database Configuration

The database URL is currently hardcoded to `sqlite:./echo_reseed.db`. To change this:

1. Modify the `database_url` variable in `src/main.rs`
2. Supported formats:
   - SQLite: `sqlite:./path/to/database.db`
   - PostgreSQL: `postgres://user:pass@localhost/dbname`
   - MySQL: `mysql://user:pass@localhost/dbname`

## Development

### Project Structure

```
src/
├── main.rs          # Application entry point and server setup
├── models.rs        # Data models and serialization
├── database.rs      # Database operations and connection
└── handlers.rs      # HTTP request handlers

migrations/
└── 001_initial.sql  # Database schema migration
```

### Adding New Endpoints

1. Add the route in `src/main.rs`
2. Implement the handler in `src/handlers.rs`
3. Add any new models to `src/models.rs` if needed

### Database Migrations

To add new migrations:

1. Create a new file in `migrations/` with the next number (e.g., `002_add_new_table.sql`)
2. Add your SQL schema changes
3. The migration will run automatically on server startup

## Security Considerations

- **Key Management**: Currently uses placeholder keys. Implement proper key generation and rotation
- **Authentication**: No authentication is implemented. Add API keys or other auth mechanisms for production
- **Input Validation**: Add proper validation for IP addresses and key formats
- **Rate Limiting**: Consider adding rate limiting to prevent abuse
- **HTTPS**: Use HTTPS in production environments

## Testing

Test the API endpoints using curl or any HTTP client:

```bash
# Health check
curl http://localhost:8080/health

# Get keys
curl http://localhost:8080/api/v1/keys

# Upload router info
curl -X POST http://localhost:8080/api/v1/router-info \
  -H "Content-Type: application/json" \
  -d '{
    "ip_address": "192.168.1.100",
    "static_key": "test_static_key",
    "signing_key": "test_signing_key"
  }'

# Download netdb
curl http://localhost:8080/api/v1/netdb

# List routers
curl http://localhost:8080/api/v1/routers
```

## License

This project is provided as-is for educational and development purposes.
