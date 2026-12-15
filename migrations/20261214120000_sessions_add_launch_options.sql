-- Sessions module: the CLI options each session is launched with (JSON, the Provider module's
-- `LaunchOptionsView` shape), reused on restart and resume. NULL (rows of an older app): the
-- provider's defaults.
ALTER TABLE sessions ADD COLUMN launch_options TEXT;
