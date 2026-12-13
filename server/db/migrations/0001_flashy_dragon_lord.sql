ALTER TABLE `compra` ADD `origem` text;--> statement-breakpoint
ALTER TABLE `compra` ADD `titulo_original` text;--> statement-breakpoint
ALTER TABLE `compra` ADD `importacao_chave` text;--> statement-breakpoint
CREATE UNIQUE INDEX `compra_importacao_chave_unico` ON `compra` (`importacao_chave`);