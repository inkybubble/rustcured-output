# How it works

## The request

`ask_json` checks the schema, then sends it as `response_format` with
rusticpie's `Client::chat`, to `/v1/chat/completions`. LM Studio limits the
model's output to JSON that matches it:

```json
{"model": "nvidia/nemotron-3-nano-4b", "messages": [{"role": "user", "content": "..."}],
 "response_format": {"type": "json_schema", "json_schema": {"name": "answer", "schema": {}}},
 "max_tokens": 4096}
```

## The answer

The model writes the answer as JSON text. `ask_json` parses it into a `Json`
value, and `ask` passes that to your type's `from_json`.

`ask_json_full` sends the same request with `Client::chat_full`, to LM Studio's
own `/api/v0/chat/completions`. It returns a `FullAnswer`: the `json`, the
model's `reasoning`, if any, and rusticpie's `Stats`, the token counts and
timings. The client's settings, such as `max_tokens` and `timeout`, are in
rusticpie's README.

## Errors

| `Error` variant | Meaning                                                                                          |
|-----------------|--------------------------------------------------------------------------------------------------|
| `Request`       | rusticpie's error: the server is down, stuck or replied with an error, or the answer was cut off |
| `Schema`        | `schema::check` found a mistake in the schema                                                    |
| `Answer`        | the answer isn't JSON, or doesn't fit the type                                                   |
