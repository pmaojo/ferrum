# Full Demo

Example showcasing multiple Ferrum plugins working together.
It enables password auth, GraphQL schema generation and a cron job.

```bash
# install ferrum locally
cargo install --path ../../apps/cli

# add required plugins and compile
ferrum add auth-password
ferrum add graphql
ferrum add cron
ferrum compile gen/app.yaml

# run the app
ferrum dev
```
