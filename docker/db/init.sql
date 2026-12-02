-- Create user for the app
CREATE USER inverzni_zastavky PASSWORD 'inverzni_zastavky';
-- Create database for the app
CREATE DATABASE inverzni_zastavky;
-- Grant rights to the created user to access the created database
GRANT ALL PRIVILEGES ON DATABASE inverzni_zastavky TO inverzni_zastavky;