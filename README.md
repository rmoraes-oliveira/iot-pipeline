# IoT Pipeline

Pipeline de coleta e visualização de dados de sensores IoT em tempo real.

## Arquitetura

```
Sensores (publishers MQTT)
        ↓
      EMQX (broker MQTT)
        ↓
  Subscriber Rust (consome mensagens e grava no InfluxDB)
        ↓
    InfluxDB (banco de séries temporais)
        ↓
  Dashboard Rails (visualização com gráficos)
```

O Node-RED é opcional e pode ser usado para simular publishers ou criar automações.

## Tecnologias

| Componente | Tecnologia |
|---|---|
| Broker MQTT | [EMQX](https://www.emqx.io/) |
| Subscriber | Rust + [rumqttc](https://github.com/bytebeamio/rumqtt) + [influxdb2](https://github.com/aprimadi/influxdb2-rust) |
| Banco de séries temporais | [InfluxDB 2.x](https://www.influxdata.com/) |
| Dashboard | Ruby on Rails 7 + [Chartkick](https://chartkick.com/) + [Avo](https://avohq.io/) |
| Banco relacional | PostgreSQL 16 |
| Automação de fluxos | [Node-RED](https://nodered.org/) |
| Orquestração | Docker Compose |

## Tópicos MQTT

O subscriber escuta `sensors/#`. O formato esperado do tópico é:

```
sensors/<client_id>/<measurement>
```

Exemplo: `sensors/cliente-001/temperature`

O payload deve ser JSON com o valor na chave correspondente ao measurement:

```json
{"temperature": 27.3}
```

## Como rodar

### Pré-requisitos

- Docker e Docker Compose instalados

### 1. Configure as variáveis de ambiente

Crie um arquivo `.env` na raiz do projeto:

```bash
RAILS_MASTER_KEY=<conteúdo de dashboard/config/master.key>
SECRET_KEY_BASE=<gere com: cd dashboard && bundle exec rails secret>
```

### 2. Suba os containers

```bash
docker compose up -d --build
```

### 3. Acesse

| Serviço | URL |
|---|---|
| Dashboard | http://localhost:3000 |
| InfluxDB | http://localhost:8086 |
| EMQX Dashboard | http://localhost:18083 |
| Node-RED | http://localhost:1880 |

### Credenciais padrão

| Serviço | Usuário | Senha |
|---|---|---|
| InfluxDB | admin | admin123 |
| EMQX Dashboard | admin | public |

## Desenvolvimento local

### Subscriber (Rust)

```bash
cd subscriber
cargo run
```

As variáveis são lidas do `.env` local via `dotenvy`.

### Dashboard (Rails)

```bash
cd dashboard
bundle install
rails db:create db:migrate
rails server
```

As variáveis são lidas do `.env` local via `dotenv-rails`.

## Logs

```bash
docker logs -f subscriber   # subscriber Rust
docker logs -f dashboard    # Rails
docker logs -f emqx         # broker MQTT
```
