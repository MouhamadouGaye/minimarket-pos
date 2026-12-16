CREATE TABLE sales (
    id SERIAL PRIMARY KEY,
    sale_number VARCHAR(50) NOT NULL UNIQUE,
    subtotal NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (subtotal >= 0),
    discount NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (discount >= 0),
    total NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (total >= 0),
    payment_method VARCHAR(30) NOT NULL CHECK (
        payment_method IN (
            'cash',
            'card',
            'mobile_money',
            'other'
        )
    ),
    amount_received NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (amount_received >= 0),
    change_due NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (change_due >= 0),
    status VARCHAR(20) NOT NULL DEFAULT 'completed' CHECK (
        status IN (
            'completed',
            'cancelled',
            'refunded'
        )
    ),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_sales_created_at ON sales(created_at);
CREATE INDEX idx_sales_number ON sales(sale_number);