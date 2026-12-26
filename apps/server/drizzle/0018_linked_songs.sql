CREATE TABLE `lmp_linked_songs` (
	`user_id` integer NOT NULL,
	`track_id` text NOT NULL,
	`song` text NOT NULL,
	PRIMARY KEY(`user_id`, `track_id`),
	FOREIGN KEY (`user_id`) REFERENCES `users`(`id`) ON UPDATE no action ON DELETE cascade
);
