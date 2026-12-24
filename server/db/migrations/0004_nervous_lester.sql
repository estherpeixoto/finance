CREATE TABLE `conta_fixa` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`descricao` text NOT NULL,
	`valor_padrao_centavos` integer NOT NULL,
	`dia_vencimento` integer NOT NULL,
	`categoria_id` integer,
	`arquivada_em` text,
	`criado_em` text DEFAULT CURRENT_TIMESTAMP NOT NULL,
	FOREIGN KEY (`categoria_id`) REFERENCES `categoria`(`id`) ON UPDATE no action ON DELETE no action
);
--> statement-breakpoint
CREATE UNIQUE INDEX `conta_fixa_descricao_unique` ON `conta_fixa` (`descricao`);--> statement-breakpoint
CREATE TABLE `conta_mensal` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`conta_fixa_id` integer NOT NULL,
	`mes_referencia` text NOT NULL,
	`valor_centavos` integer NOT NULL,
	`data_vencimento` text NOT NULL,
	`paga_em` text,
	FOREIGN KEY (`conta_fixa_id`) REFERENCES `conta_fixa`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE UNIQUE INDEX `conta_mensal_conta_mes_unico` ON `conta_mensal` (`conta_fixa_id`,`mes_referencia`);