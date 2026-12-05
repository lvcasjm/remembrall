INSERT INTO category (title, description)
SELECT 'Uncategorised', 'Default category for media created before categories existed'
WHERE NOT EXISTS (SELECT 1 FROM category WHERE title = 'Uncategorised');

CREATE TABLE media_new (
    id INTEGER PRIMARY KEY,
    title VARCHAR(255) NOT NULL,
    description VARCHAR(255) NOT NULL,
    media_type VARCHAR(255) NOT NULL,
    completed_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    category_id INTEGER NOT NULL REFERENCES category(id) ON DELETE RESTRICT
);

INSERT INTO media_new (id, title, description, media_type, completed_at, category_id)
SELECT id, title, description, media_type, completed_at,
       (SELECT id FROM category WHERE title = 'Uncategorised')
FROM media;

DROP TABLE media;
ALTER TABLE media_new RENAME TO media;
CREATE INDEX IF NOT EXISTS idx_media_category_id ON media(category_id);
