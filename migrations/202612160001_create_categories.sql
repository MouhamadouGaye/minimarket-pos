CREATE TABLE categories (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL UNIQUE,
    description TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Catégories initiales
INSERT INTO categories (name, description)
VALUES ('Alimentation', 'Produits alimentaires'),
    ('Boissons', 'Boissons et eaux'),
    ('Hygiène', 'Produits d''hygiène corporelle'),
    ('Entretien', 'Produits ménagers et entretien'),
    ('Épicerie', 'Produits d''épicerie'),
    ('Divers', 'Autres produits') ON CONFLICT (name) DO NOTHING;