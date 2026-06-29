ALTER TABLE qsl_receipts
    DROP CONSTRAINT IF EXISTS qsl_receipts_link_type_check;

ALTER TABLE qsl_receipts
    ADD CONSTRAINT qsl_receipts_link_type_check
    CHECK (link_type IN ('static', 'dynamic', 'manual'));
