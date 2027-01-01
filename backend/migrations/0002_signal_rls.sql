ALTER TABLE signals ENABLE ROW LEVEL SECURITY;
ALTER TABLE signals FORCE ROW LEVEL SECURITY;

CREATE POLICY signals_tenant_isolation ON signals
    USING (organization_id = current_setting('app.organization_id', true)::UUID)
    WITH CHECK (organization_id = current_setting('app.organization_id', true)::UUID);
