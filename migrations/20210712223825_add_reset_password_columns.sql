ALTER TABLE app_user ADD last_reset_password_request TIMESTAMP(0) WITH TIME ZONE DEFAULT NULL;
ALTER TABLE app_user ADD reset_password_code VARCHAR(50) DEFAULT NULL;
CREATE INDEX IDX_88BDF3E9B6FEB38C ON app_user (reset_password_code);
