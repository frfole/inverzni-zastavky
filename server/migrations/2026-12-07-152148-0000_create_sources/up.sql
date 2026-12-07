CREATE TABLE sources(
    id SERIAL4 NOT NULL,
    identifier VARCHAR(32) NOT NULL,
    name VARCHAR(128) NOT NULL,
    imported_at TIMESTAMP NOT NULL,
    CONSTRAINT sources__pk PRIMARY KEY (id),
    CONSTRAINT sources__uk_identifier UNIQUE (identifier)
);

COMMENT ON TABLE sources IS 'List of sources used in the app';
COMMENT ON COLUMN sources.identifier IS 'Identifier of the source (essentially short name of source)';
COMMENT ON COLUMN sources.name IS 'Name of the source';
COMMENT ON COLUMN sources.imported_at IS 'UTC time at which the source was imported';

CREATE TABLE source_links(
    id SERIAL4 NOT NULL,
    source INT4 NOT NULL,
    link VARCHAR(512) NOT NULL,
    note VARCHAR(512) NULL,
    CONSTRAINT source_links__pk PRIMARY KEY (id),
    CONSTRAINT source_links__fk_source
        FOREIGN KEY (source)
            REFERENCES sources (id)
            ON DELETE CASCADE,
    CONSTRAINT source_links__uk_link UNIQUE (source, link)
);

COMMENT ON TABLE source_links IS 'List of links related to the source';
COMMENT ON COLUMN source_links.id IS 'ID of the source related link';
COMMENT ON COLUMN source_links.link IS 'The link';
COMMENT ON COLUMN source_links.note IS 'Note for the related link';
