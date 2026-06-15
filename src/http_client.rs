use futures::future::BoxFuture;
use http::HeaderValue;
use http_client::{AsyncBody, HttpClient};

pub struct SimpleHttpClient {
    client: reqwest::blocking::Client,
}

impl SimpleHttpClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::blocking::Client::new(),
        }
    }
}

impl HttpClient for SimpleHttpClient {
    fn user_agent(&self) -> Option<&HeaderValue> {
        None
    }
    fn proxy(&self) -> Option<&url::Url> {
        None
    }
    fn send(
        &self,
        req: http::Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<http::Response<AsyncBody>>> {
        let client = self.client.clone();
        let (parts, _body) = req.into_parts();
        let url = format!("{}", parts.uri);
        let method = parts.method.as_str().to_string();
        let headers: Vec<(String, String)> = parts
            .headers
            .iter()
            .filter_map(|(n, v)| {
                v.to_str()
                    .ok()
                    .map(|s| (n.as_str().to_string(), s.to_string()))
            })
            .collect();

        Box::pin(async move {
            let result = smol::unblock(move || {
                let mut builder = client.request(
                    reqwest::Method::from_bytes(method.as_bytes())?,
                    &url,
                );
                for (name, value) in headers {
                    builder = builder.header(&name, value);
                }
                Ok::<_, anyhow::Error>(builder.send()?)
            })
            .await;
            let resp = result?;
            let status = http::StatusCode::from_u16(resp.status().as_u16())?;
            let mut response_builder = http::Response::builder().status(status);
            for (key, val) in resp.headers() {
                response_builder = response_builder.header(key.as_str(), val);
            }
            let bytes = resp.bytes()?;
            let body = AsyncBody::from(bytes.to_vec());
            Ok(response_builder.body(body)?)
        })
    }
}
