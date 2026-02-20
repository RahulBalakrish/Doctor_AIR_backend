Use this folder for database initialization.

Current baseline:
- 0000_full_init.sql: creates all required tables and indexes for a fresh database.

To initialize a new database:
1) Create the database (if needed).
2) Run:
   psql -U doctor_air_app -d doctor_air_backend -f migrations/0000_full_init.sql
