# MVP — Minhas Finanças

## Objetivo

Responder rápido: **quanto vou pagar e quando?**

O maior risco é o atrito de entrada. Lançar uma compra tem que levar 2–3 toques.

## Dentro do MVP

### Cartões
- Cadastro: nome, limite, dia de fechamento, dia de vencimento, cor
- Listagem com limite e datas

### Faturas
- Criadas automaticamente quando necessário (fatura aberta ou fatura futura de parcela)
- Fechamento automático pela data (status derivado)
- Pagamento manual: botão "Marcar como paga" (e desfazer)
- Datas de fechamento/vencimento editáveis por fatura (bancos mudam em feriados)
- Detalhe da fatura: total, status, datas, lista de lançamentos

### Lançamentos
- Formulário, nesta ordem: valor → descrição → categoria → parcelas → fatura
- A fatura vem com a aberta do cartão pré-selecionada; o `<select>` permite escolher outra (fechada ou futura)
- Data da compra: opcional, autopreenchida com hoje, escondida em "Mais opções"
- Parcelamento: 1x a 24x
- Editar e excluir lançamento (excluir uma compra parcelada exclui todas as parcelas)

### Tela inicial
- Seletor de cartão
- Fatura aberta: total, fecha em, vence em
- Limite disponível (limite − parcelas em faturas não pagas)
- Próximas 3 faturas com o valor já comprometido
- Últimos lançamentos
- Botão "+" para novo lançamento

### PWA
- Instalável no celular
- Funciona bem a 390px de largura

## v2 (pós-MVP)

- **Importação de fatura por CSV** (Fase 9): começou pelo Nubank, com dedup e nome
  "fantasia" editável. Estrutura extensível para outros bancos.
- **Importação do Itaú por planilha** (Fase 12): lê o xlsx que o Itaú envia (descompacta com
  `fflate`, parser próprio), com parcela em coluna própria e vencimento detectado do arquivo.
- **Importação do Banco Inter por CSV**: parser do CSV do Inter (parcela na coluna "Tipo",
  valor "R$ x,yy", data da compra); ignora a linha de pagamento da fatura anterior.
- **Divisão de despesas** (Fase 10): dividir uma linha da fatura com pessoas (cadastro
  reutilizável), controlar quem deve e quem pagou. É um "a receber" — não altera a fatura
  nem o limite — e sobrevive à reimportação do CSV.
- **Arquivar lançamento** (Fase 11): soft delete de uma dívida — sai do total da fatura e do
  limite, vai para uma seção "Arquivados" e não volta na reimportação do CSV. Resolve o
  estorno negativo ("pagamento recebido") do Nubank que negativava a fatura.
- **Versão desktop + modo escuro** (Fase 13): layout adaptativo (sidebar no desktop, barra
  inferior no mobile), telas em tokens com dark mode seguindo o sistema, e tela de detalhe do
  lançamento. A linha da fatura passou a abrir o detalhe (fim do overflow das ações na linha).

## v3 — Contas fixas da casa

Controle das contas recorrentes (aluguel, luz, água, internet, diarista…), em paralelo ao
cartão. Template (`conta_fixa`) que gera uma ocorrência por mês, pré-preenchida com o valor
padrão (editável, porque varia). Status por vencimento (a vencer/vencida/paga), marcar paga.

- **Fase 14:** a tela do mês (lista, totais, marcar paga, nova conta).
- **Fase 15:** importação por CSV `descricao;valor;data_vencimento`, com vínculo por descrição.
- **Fase 16:** divisão entre pessoas igual à do cartão, **salva e repetida de um mês para o
  outro** (reusa `pessoa`/`divisao`).

## Relatório por pessoa (Fase 17)

Na tela de Pessoas, tocar numa pessoa abre o relatório do que ela deve: os lançamentos em
aberto (cartão + contas da casa), agrupados por mês, com o total que bate com o da lista. Dá
para **exportar como imagem** (PNG gerado em canvas) e enviar para a pessoa pelo compartilhamento
do celular. Só entram dados daquela pessoa (nada de outras, da sua parte ou de limites).

A lista ainda tem a linha **"Você"**: quanto a própria Esther deve, líquido — tudo que está em
aberto (faturas + contas) menos o que ela tem a receber das outras pessoas.

## Fora do MVP

- Open Finance / integração com bancos
- Importação OFX (o CSV já entrou na v2)
- Pagamento parcial, juros, rotativo
- Estornos e créditos na fatura
- Orçamento por categoria e alertas
- Gráficos por categoria
- Compartilhamento entre contas (multiusuário **com dados separados** + login/esqueci-senha entraram depois — ver `docs/decisoes.md` 2026-12-28 e `plano.md` Fase A)
- Conta corrente, investimentos, metas
- Modo offline com sincronização

## Telas de referência

Claude Design: https://claude.ai/artifact/6RMiLL3KQ2fLn9HwS2vN7W
(Início, Novo lançamento, Detalhe da fatura, Cartões)
