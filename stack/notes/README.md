# notes

A small example app built from the whole stack: [`ui`](../ui/README.md) renders the page on the server, [`json`](../json/README.md) reads and writes the API, [`http`](../http/README.md) routes, and [`server`](../server/README.md) owns the socket. Copy it to start your own.

```sh
STACK_OUT=out stack/test.sh notes   # tests, then builds the program to out/notes
out/notes 127.0.0.1:8080            # or set PORT; the default is 0.0.0.0:8080
curl -X POST -d '{"text": "hello"}' 127.0.0.1:8080/api/notes
curl 127.0.0.1:8080/api/notes       # {"notes":["hello"]}
open http://127.0.0.1:8080/
```

| Route | What it does |
|---|---|
| `GET /` | The page, with every note escaped, so a note can't add markup or script |
| `GET /api/notes` | `{"notes": [...]}` |
| `POST /api/notes` | Takes `{"text": "..."}`, 1 to 500 characters; anything else gets 400 |
| `GET /health` | `ok`, for load balancers and container checks |

Notes live in memory, and only the newest 100 are kept. A database crate will come later.
