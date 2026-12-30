# Fio no app do Gemini

O Fio dentro do próprio Gemini, com a sua conta Google. Funciona no computador e no celular, sem instalar nada. Para maiores de 18 anos.

## Colocar (uma vez só, uns 3 minutos)

1. Baixe o arquivo [`fio.zip`](fio.zip): abra o link e clique no botão de baixar, no canto direito. **Não precisa descompactar.**
2. No computador, abra [gemini.google.com](https://gemini.google.com) e entre na sua conta.
3. Na barra lateral, clique em **Personalizar** e depois em **Habilidades**. Se **Personalizar** não aparecer, clique antes em **Mais**.
4. Clique em **Criar**, escolha **upload** e selecione o `fio.zip`.
5. Confira e clique em **Criar**. Pronto: ele também aparece no celular, na mesma conta.

**Só tem celular?** Abra o [`SKILL.md`](fio/SKILL.md), copie o texto e mande ao Gemini: `Crie uma habilidade chamada fio com estas instruções, sem mudar nada:` com o texto embaixo. Assim ele fica sem os arquivos de apoio: o modo artigo fica mais simples, e o Gemini pode resumir algo. Prefira o computador se puder.

**Já tinha uma versão antiga?** Na página de Habilidades, abra o **fio**, clique em **Mais** e em **Substituir**, e envie o arquivo novo.

## Primeira aula

Abra uma conversa nova, digite `/` e escolha **fio** (em algumas contas o atalho é `@`). Depois escreva o que quer. Exemplos para copiar:

- `quero entender juros compostos, tenho 10 minutos`
- `tenho prova de estatística dia 20, monta uma trilha comigo`
- `quero entender este artigo inteiro e como ele funciona` (e anexe o PDF)
- `me ensina por estas anotações` (e anexe o arquivo ou uma foto do caderno)
- `só 2 minutos, estou sem energia`

Responda do seu jeito. Chute vale, e errar faz parte da aula.

| Se você... | Diga |
|---|---|
| não sabe responder | **travei** |
| já conhece aquilo | **já sei** |
| quer um desafio | **mais fundo** |
| se distraiu e perdeu o fio | **me perdi** |
| precisa sair | **parar** |

## Aprender um artigo inteiro

Anexe o **PDF**, não só o link: pelo link o Gemini às vezes lê apenas o resumo. O Fio começa pelo problema que o artigo resolve, segue para a ideia, o funcionamento passo a passo com um exemplo pequeno, as provas e os limites. Ele diz em que seção está cada coisa e o que é opinião dele.

- Diga para que precisa, se souber: `preciso apresentar`, `quero reproduzir`, `quero criticar`.
- **mapa** mostra o que você já entendeu e o que falta.
- **ficha** entrega o resumo de uma página, com a sua explicação junto.

Um artigo costuma levar algumas aulas curtas. Dá para parar em qualquer ponto.

## Voltar outro dia

**O jeito mais fácil é usar uma conversa para cada assunto.** Fixe a conversa no Gemini, volte nela e diga **voltei**. O Fio começa por uma revisão curta e segue de onde parou.

No fim da aula ele entrega um **cartão** com o que você acertou, o que falta rever e a data da próxima revisão. Guarde nas suas notas. Se a conversa ficar longa ou o Gemini começar a fugir do combinado, abra uma nova, chame o **fio** e cole o cartão.

### Lembretes (opcional)

- **Agenda:** no fim da aula, aceite quando ele oferecer. O Google Workspace precisa estar conectado ao Gemini.
- **Pergunta do dia:** abaixo da caixa de texto, clique em **Tarefa** e envie o pedido abaixo com o seu cartão no fim. Precisa do Histórico ligado e de uma conta pessoal. Sem assinatura, o Google permite uma vez por dia, em um período do dia e não em hora exata.

```
Todo dia, à noite, use a habilidade /fio e me mande uma única pergunta de revisão deste cartão, sem a resposta:
```

## Se algo sair errado

| O que aconteceu | O que fazer |
|---|---|
| Ele despejou a aula inteira | Diga `um passo por vez` |
| Voltou a responder como o Gemini comum | Digite `/`, escolha **fio** de novo e diga `voltei` |
| Uma conta ou um fato parece errado | Diga `confere isso`. O Gemini erra: confirme no seu material antes de uma prova |
| O upload falhou | Envie o `fio.zip` do jeito que baixou, sem abrir nem renomear o que está dentro |

## O que muda em relação ao programa

| | Programa | App do Gemini |
|---|---|---|
| Instalar | Fio e Antigravity | Nada, só enviar um arquivo |
| Celular | Não | Sim |
| Revisões | O Fio calcula e guarda | Pela conversa, pelo cartão ou pela agenda |
| Constelação e desenhos que se mexem | Sim | Não |
| Seguir as regras de ensino | O programa confere cada passo | Depende do Gemini, que pode escapar delas |

O Google avisa que habilidades ainda não funcionam junto com o Canvas, o Deep Research e o Aprendizado Guiado.

## Privacidade

A conversa acontece no Gemini e segue as configurações da sua conta Google. O Fio não recebe nada. Este projeto não é um produto do Google.

## O que já foi conferido

Passos lidos na Ajuda do Gemini em 30/12/2026: [habilidades](https://support.google.com/gemini/answer/17094296?hl=pt-BR), [formato do arquivo](https://support.google.com/gemini/answer/18977944?hl=pt-BR) e [agendamentos](https://support.google.com/gemini/answer/17094710?hl=pt-BR). **Ainda não testado em uma conta real**, nem o envio, nem a agenda, nem a pergunta do dia.

Para mudar o Fio: edite `gemini/fio/` e rode `python tools/build_gemini_skill.py`, que confere as regras do Google e refaz o zip.
