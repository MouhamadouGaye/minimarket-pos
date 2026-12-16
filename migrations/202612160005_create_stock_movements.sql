CREATE TABLE stock_movements (
    id SERIAL PRIMARY KEY,
    product_id INTEGER NOT NULL,
    movement_type VARCHAR(30) NOT NULL CHECK (
        movement_type IN (
            'purchase',
            'sale',
            'adjustment',
            'return'
        )
    ),
    quantity_delta INTEGER NOT NULL CHECK (quantity_delta <> 0),
    reason TEXT,
    reference VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_stock_movements_product FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT
);
CREATE INDEX idx_stock_movements_product ON stock_movements(product_id);
CREATE INDEX idx_stock_movements_created_at ON stock_movements(created_at);