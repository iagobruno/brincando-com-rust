# Brincando com Laravel for Rust

Este é um pequeno projeto de estudo para experimentar o [Laravel for Rust](https://laravel.com/rust). A aplicação expõe uma API REST simples para criar e administrar postagens e comentários. Ela não usa autenticação e serve apenas para testes.

## Rotas disponíveis

Todas as rotas da API usam o prefixo `/api`. Para criar ou editar recursos, envie `Content-Type: application/json` e um corpo JSON.

| Método | Rota | Descrição |
| --- | --- | --- |
| `GET` | `/api/posts` | Lista postagens da mais recente para a mais antiga, cada uma com seus comentários da mais antiga para a mais recente. |
| `POST` | `/api/posts` | Cria uma postagem. |
| `GET` | `/api/posts/{post}` | Mostra uma postagem e seus comentários. |
| `PUT` | `/api/posts/{post}` | Edita uma postagem. |
| `DELETE` | `/api/posts/{post}` | Remove uma postagem e seus comentários. |
| `POST` | `/api/posts/{post}/comments` | Adiciona um comentário à postagem. |
| `PUT` | `/api/posts/{post}/comments/{comment}` | Edita um comentário da postagem. |
| `DELETE` | `/api/posts/{post}/comments/{comment}` | Remove um comentário da postagem. |

Postagens recebem `title` e `body`; comentários recebem `body`. Por exemplo:

```json
{
  "title": "Minha postagem",
  "body": "Conteúdo da postagem"
}
```

## Instalação e execução local

Você precisa de Rust, Node.js e npm. O projeto usa SQLite, habilitado no `Cargo.toml`, e cria o arquivo do banco quando a aplicação se conecta.

1. Clone o repositório e entre na pasta do projeto:

   ```sh
   git clone <url-do-repositorio> brincando-com-rust
   cd brincando-com-rust
   ```

2. Prepare o ambiente e instale as dependências do frontend:

   ```sh
   cp .env.example .env
   ```

   No `.env`, configure o banco para SQLite:

   ```ini
   DB_CONNECTION=sqlite
   DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
   ```

   Gere a chave local da aplicação e instale as dependências JavaScript:

   ```sh
   cargo run -- key:generate
   npm install
   ```

3. Rode as migrations:

   ```sh
   cargo run -- migrate
   ```

4. Inicie a aplicação:

   ```sh
   cargo run
   ```

   O servidor fica disponível em `http://127.0.0.1:8000`. Para desenvolver com recarga automática do servidor e do frontend, use `npm run dev`.

## Build e deploy em produção

Gere os assets do frontend e compile o binário otimizado:

```sh
npm run build
cargo build --release
```

O executável ficará em `target/release/brincando-com-rust`. No servidor, disponibilize o binário junto às pastas `public/`, `resources/views/` e `storage/`. Configure as variáveis de ambiente de produção, por exemplo:

```ini
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:<chave-gerada-para-producao>
APP_URL=https://seu-dominio.example
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
SERVER_HOST=0.0.0.0
SERVER_PORT=8000
```

Gere uma chave própria de produção com `target/release/brincando-com-rust key:generate --show` e configure o valor resultante em `APP_KEY`. Não reutilize a chave local nem publique o arquivo `.env`.

Execute as migrations e inicie o servidor a partir da pasta da aplicação:

```sh
target/release/brincando-com-rust migrate --force
target/release/brincando-com-rust
```

Mantenha o processo rodando com um gerenciador de serviços, como systemd ou o gerenciador da plataforma de hospedagem.

> O primeiro build demora bastante mas , depois disso, builds incrementais são rápidos pois o Rust recompila apenas o que mudou.
