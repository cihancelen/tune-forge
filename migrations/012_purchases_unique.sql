-- A payment intent is recorded once, and a buyer owns a preset once
DROP INDEX idx_purchases_stripe;
CREATE UNIQUE INDEX idx_purchases_stripe ON purchases(stripe_payment_intent);
CREATE UNIQUE INDEX idx_purchases_buyer_preset ON purchases(buyer_id, preset_id);
