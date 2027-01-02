ALTER TABLE settings ADD COLUMN damage_numbers INTEGER NOT NULL DEFAULT 1 CHECK(damage_numbers IN (0,1));
ALTER TABLE settings ADD COLUMN graphics_quality INTEGER NOT NULL DEFAULT 2 CHECK(graphics_quality BETWEEN 0 AND 3);
ALTER TABLE settings ADD COLUMN show_fps INTEGER NOT NULL DEFAULT 0 CHECK(show_fps IN (0,1));
ALTER TABLE settings ADD COLUMN joystick_size INTEGER NOT NULL DEFAULT 100 CHECK(joystick_size BETWEEN 75 AND 125);
ALTER TABLE settings ADD COLUMN sensitivity INTEGER NOT NULL DEFAULT 100 CHECK(sensitivity BETWEEN 50 AND 150);
ALTER TABLE settings ADD COLUMN joystick_position INTEGER NOT NULL DEFAULT 1 CHECK(joystick_position BETWEEN 0 AND 2);
ALTER TABLE settings ADD COLUMN dynamic_joysticks INTEGER NOT NULL DEFAULT 1 CHECK(dynamic_joysticks IN (0,1));
PRAGMA user_version = 2;
