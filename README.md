# inverzni-zastavky

A tool to associate physical location of bus stops with stops in timetables from [CISJŘ](https://portal.cisjr.cz).

## Context

Czech law establishes _Celostání informační systém o jízdních řádech_ and mandates for timetables to be published in machine-readable format. [^currentLaw] The published data has couples problems that make it almost useless for navigation:
- Bus stops are not uniquely named (There exist two different stops with the same name)
- Each physical stop can have multiple names
- It does not contain physical location of bus stops

Recently new law 222/2026 Sb. was published, that would require for bus stop locations to be published in machine-readable format. [^newLaw] But it seems like the data will be published at 2029-01-01. [^newData]

Until then possible sources of locations are:
- Administrative regions (exception exist) which publish bus stops in their regions in varying quality
- Some operators (such as PID)
- maps (OSM)
- aerial imagery (CUZK)
- municipality websites if allowed
- photos published under permissive license (Wikimedia Commons, Mapillary, Paranomax)

## Running

1. Create `.env` file
2. Start database `docker compose up -d`
   - Postgres is configured to listen on loopback interface of the host machine
   - It is initialized with
     - Database `inverzni_zastavky`
     - User `inverzni_zastavky` with password `inverzni_zastavky` and rights to access `inverzni_zastavky` database

## File structure

- `docker`
  - config files for docker containers
- `run`
  - `db-data`
    - Database data
- `server`
  - backend source

[^currentLaw]: https://e-sbirka.gov.cz/sb/2014/122/2025-07-01#par_9
[^newLaw]: https://e-sbirka.cz/sb/2026/222
[^newData]: https://data.gov.cz/n%C3%A1vrh-na-datovou-sadu-k-otev%C5%99en%C3%AD?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fpodn%C4%9Bty-na-data-k-otev%C5%99en%C3%AD%2FR82
