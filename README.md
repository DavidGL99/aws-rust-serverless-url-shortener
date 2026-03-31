# URL Shortener (Rust + AWS)

Small serverless project to shorten URLs using Rust and AWS.

---

##  Stack

* Rust (Lambda)
* AWS Lambda (custom runtime)
* API Gateway (HTTP API)
* DynamoDB
* AWS SAM

---

##  Endpoints

### Create Short URL

```bash
curl -X POST 'https://YOUR_API_ID.execute-api.eu-west-1.amazonaws.com/shorten' \
  -H "Content-Type: application/json" \
  -d '{"url": "https://example.com"}'
```

Response:

```json
{ "code": "abc123" }
```

---

### Redirect

```bash
curl -L https://YOUR_API_ID.execute-api.eu-west-1.amazonaws.com/{code}
```

---

##  How it works

* `POST /shorten` → saves `{code, url}` in DynamoDB
* `GET /{code}` → returns redirect (302) to the original URL

---

##  Deploy

```bash
sam build
sam deploy --guided
```

---

##  Structure

```
src/bin/shorten.rs
src/bin/redirect.rs
template.yaml
```

---

##  Notes

Simple project to learn:

* Lambda with Rust
* Integration with DynamoDB
* Deploy with SAM
