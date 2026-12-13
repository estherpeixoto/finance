CREATE TABLE `divisao` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`parcela_id` integer NOT NULL,
	`pessoa_id` integer NOT NULL,
	`valor_centavos` integer NOT NULL,
	`recebido_em` text,
	`criado_em` text DEFAULT CURRENT_TIMESTAMP NOT NULL,
	FOREIGN KEY (`parcela_id`) REFERENCES `parcela`(`id`) ON UPDATE no action ON DELETE cascade,
	FOREIGN KEY (`pessoa_id`) REFERENCES `pessoa`(`id`) ON UPDATE no action ON DELETE no action
);
--> statement-breakpoint
CREATE UNIQUE INDEX `divisao_parcela_pessoa_unico` ON `divisao` (`parcela_id`,`pessoa_id`);--> statement-breakpoint
CREATE TABLE `pessoa` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`nome` text NOT NULL,
	`criado_em` text DEFAULT CURRENT_TIMESTAMP NOT NULL
);
--> statement-breakpoint
CREATE UNIQUE INDEX `pessoa_nome_unique` ON `pessoa` (`nome`);