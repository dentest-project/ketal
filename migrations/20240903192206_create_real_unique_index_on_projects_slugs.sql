DROP INDEX uniq_2fb3d0ee32c8a3de989d9b62;
CREATE UNIQUE INDEX uniq_project_slug ON project (COALESCE(organization_id, '00000000-0000-0000-0000-000000000000'), slug);
