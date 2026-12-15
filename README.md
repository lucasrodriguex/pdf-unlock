# pdf-unlock

CLI para remover a senha de um PDF. Você precisa saber a senha: a ferramenta não quebra senhas.

## Instalação

Requer [uv](https://docs.astral.sh/uv/).

```sh
git clone git@github.com:lucasrodriguex/pdf-unlock.git
cd pdf-unlock
uv tool install --editable .
```

O comando `pdf-unlock` fica disponível globalmente (`~/.local/bin`).

## Uso

```sh
pdf-unlock arquivo.pdf                  # pede a senha sem exibir na tela
pdf-unlock arquivo.pdf -p minhasenha    # senha pela linha de comando
PDF_PASSWORD=minhasenha pdf-unlock arquivo.pdf
pdf-unlock arquivo.pdf -o saida.pdf     # define o arquivo de saída
```

- Sem `-o`, a saída é `<nome>_unlocked.pdf`. O original não é alterado.
- Ordem de busca da senha: `-p`, variável `PDF_PASSWORD`, prompt.
- PDFs que abrem normalmente mas bloqueiam imprimir/copiar (senha de permissões): pressione Enter no prompt, com senha vazia.

## Códigos de saída

| Código | Significado |
| --- | --- |
| 0 | Sucesso |
| 1 | Senha errada ou arquivo não encontrado |
| 2 | Saída igual à entrada |

## Desenvolvimento

```sh
uv sync --extra dev
uv run pytest
```
