CREATE TABLE organization_issue_tracker_configuration (issue_tracker VARCHAR(255) NOT NULL, organization_id UUID NOT NULL, access_token VARCHAR(256) NOT NULL, PRIMARY KEY(organization_id, issue_tracker));
CREATE INDEX IDX_C17D40932C8A3DE ON organization_issue_tracker_configuration (organization_id);
ALTER TABLE organization_issue_tracker_configuration ADD CONSTRAINT FK_C17D40932C8A3DE FOREIGN KEY (organization_id) REFERENCES organization (id) NOT DEFERRABLE INITIALLY IMMEDIATE;
