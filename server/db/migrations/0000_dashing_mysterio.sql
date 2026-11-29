CREATE TABLE `cartao` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`nome` text NOT NULL,
	`cor` text NOT NULL,
	`limite_centavos` integer NOT NULL,
	`dia_fechamento` integer NOT NULL,
	`dia_vencimento` integer NOT NULL,
	`criado_em` text DEFAULT CURRENT_TIMESTAMP NOT NULL
);
--> statement-breakpoint
CREATE TABLE `categoria` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`nome` text NOT NULL
);
--> statement-breakpoint
CREATE UNIQUE INDEX `categoria_nome_unique` ON `categoria` (`nome`);--> statement-breakpoint
CREATE TABLE `compra` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`cartao_id` integer NOT NULL,
	`descricao` text NOT NULL,
	`categoria_id` integer NOT NULL,
	`valor_total_centavos` integer NOT NULL,
	`num_parcelas` integer NOT NULL,
	`data_compra` text,
	`criado_em` text DEFAULT CURRENT_TIMESTAMP NOT NULL,
	FOREIGN KEY (`cartao_id`) REFERENCES `cartao`(`id`) ON UPDATE no action ON DELETE no action,
	FOREIGN KEY (`categoria_id`) REFERENCES `categoria`(`id`) ON UPDATE no action ON DELETE no action
);
--> statement-breakpoint
CREATE TABLE `fatura` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`cartao_id` integer NOT NULL,
	`mes_referencia` text NOT NULL,
	`data_fechamento` text NOT NULL,
	`data_vencimento` text NOT NULL,
	`paga_em` text,
	FOREIGN KEY (`cartao_id`) REFERENCES `cartao`(`id`) ON UPDATE no action ON DELETE no action
);
--> statement-breakpoint
CREATE UNIQUE INDEX `fatura_cartao_mes_unico` ON `fatura` (`cartao_id`,`mes_referencia`);--> statement-breakpoint
CREATE TABLE `parcela` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`compra_id` integer NOT NULL,
	`fatura_id` integer NOT NULL,
	`numero` integer NOT NULL,
	`valor_centavos` integer NOT NULL,
	FOREIGN KEY (`compra_id`) REFERENCES `compra`(`id`) ON UPDATE no action ON DELETE cascade,
	FOREIGN KEY (`fatura_id`) REFERENCES `fatura`(`id`) ON UPDATE no action ON DELETE no action
);
