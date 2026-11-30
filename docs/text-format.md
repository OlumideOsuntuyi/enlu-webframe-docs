# The Webframe text format (`.wf`)

A diagram as plain text: easy to review in a pull request and to keep next to the code. The
text panel in the app, `webframe fmt` and the `.wf` export all use it. Positions are not part
of the text; the app keeps them in the `.webframe` file, and the CLI lays a `.wf` file out
automatically.

```text
title "Shop platform"
description "Each service owns its data."
style enlu            # any style id: enlu, flowchart, blueprint, scifi, spiderweb, neural, sketch
direction LR          # LR (left to right) or TB (top to bottom)

user: person "Shopper"

group services "Services" {
  orders: service "Orders" [tech: Kotlin, owner: checkout-team, status: live]
  group data "Data" {
    orders-db: database "Orders DB" [tech: PostgreSQL]
  }
}

bus: queue "Event bus" [tech: Kafka]

user -> orders: "places order" [protocol: HTTPS]
orders -> orders-db
orders ~> bus: OrderPlaced
```

## Components

`id: kind "Label" [attributes]`

- **id**: letters, digits, `-` and `_`. Used by connections and exports.
- **kind**: `person`, `client`, `device`, `gateway`, `service`, `function`, `worker`,
  `database`, `cache`, `storage`, `queue`, `model`, `external`, `note`. Optional; the default
  is `service`.
- **Label**: optional; defaults to the id with its first letter capitalised.
- **Attributes**: `tech`, `owner`, `status` (`planned`, `building`, `live`, `deprecated`),
  `tags` (`"a, b"`), `description`, `link` (repeatable). Quote values that contain commas or
  brackets.

A bare id on its own line declares a service.

## Groups

```text
group id "Label" {
  ...components and nested groups...
}
```

## Connections

| Arrow | Means |
|---|---|
| `a -> b` | A request: `a` calls `b` and waits |
| `a ~> b` | An async message or event |
| `a ..> b` | A dependency without a direct call |
| `a <-> b` | Two-way, for example a WebSocket |

Add a label after a colon (`a -> b: reads`) and a protocol in brackets
(`a -> b [protocol: gRPC]`). Chains work: `web -> api -> db`. An id used in a connection but
never declared becomes a service.

## Comments

`#` starts a comment, except inside quotes.
