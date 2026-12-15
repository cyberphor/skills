# Connect a service to a private database

A local API publishes port 8080 but its PostgreSQL database is needed only by other Compose services. Put both on the default network and keep the database port internal. Configure the API to connect to `db:5432` and keep its existing credentials and database volume.

```yaml
services:
  api:
    build: .
    ports:
      - "127.0.0.1:8080:8080"
    environment:
      DB_HOST: db
      DB_PORT: "5432"
  db:
    image: postgres:17
    environment:
      POSTGRES_PASSWORD_FILE: /run/secrets/db_password
    secrets:
      - db_password
    volumes:
      - db_data:/var/lib/postgresql/data
secrets:
  db_password:
    file: ./secrets/db-password
volumes:
  db_data:
```

This excerpt assumes the project already supplies its local database secret through that file and configures API authentication separately. Validate with `docker compose config --quiet`. In the authorized local project, check that the API can connect to the database and that `docker compose ps` lists a host mapping only for the API.
