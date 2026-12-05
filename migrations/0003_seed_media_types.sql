-- Seed the media types that existed before categories.
INSERT OR IGNORE INTO category (title, description) VALUES
    ('Movie', ''),
    ('Game', ''),
    ('Series', ''),
    ('Book', '');

-- Seed any other media types already present so existing media keeps its type.
INSERT OR IGNORE INTO category (title, description)
SELECT DISTINCT media_type, ''
FROM media
WHERE media_type IS NOT NULL AND TRIM(media_type) <> '';

-- Point existing media at the category matching its media type.
UPDATE media
SET category_id = (SELECT id FROM category WHERE title = media.media_type)
WHERE EXISTS (SELECT 1 FROM category WHERE title = media.media_type);

-- Remove the temporary default category once nothing references it.
DELETE FROM category
WHERE title = 'Uncategorised'
  AND NOT EXISTS (SELECT 1 FROM media WHERE category_id = category.id);
