CREATE TABLE `divisao_conta` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`conta_mensal_id` integer NOT NULL,
	`pessoa_id` integer NOT NULL,
	`valor_centavos` integer NOT NULL,
	`recebido_em` text,
	`criado_em` text DEFAULT CURRENT_TIMESTAMP NOT NULL,
	FOREIGN KEY (`conta_mensal_id`) REFERENCES `conta_mensal`(`id`) ON UPDATE no action ON DELETE cascade,
	FOREIGN KEY (`pessoa_id`) REFERENCES `pessoa`(`id`) ON UPDATE no action ON DELETE no action
);
--> statement-breakpoint
CREATE UNIQUE INDEX `divisao_conta_conta_pessoa_unico` ON `divisao_conta` (`conta_mensal_id`,`pessoa_id`);