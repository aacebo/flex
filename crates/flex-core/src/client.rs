use flex_identity::ApiCredential;

use crate::CoreError;

#[derive(Debug, Clone)]
pub struct ApiClient {
    credential: std::sync::Arc<dyn ApiCredential>,
    client: reqwest::Client,
    base_url: reqwest::Url,
    scope: String,
}

impl ApiClient {
    pub fn new(credential: std::sync::Arc<dyn ApiCredential>, base_url: &str, scope: &str) -> Result<Self, CoreError> {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(CoreError::from_error)?;
        let base_url = reqwest::Url::parse(base_url).map_err(CoreError::from_error)?;

        Ok(Self {
            credential,
            client,
            base_url,
            scope: scope.to_string(),
        })
    }

    pub fn url(&self, segments: &[&str]) -> Result<reqwest::Url, CoreError> {
        let mut url = self.base_url.clone();
        let mut path = url
            .path_segments_mut()
            .map_err(|_| CoreError::from_message("Invalid API base URL"))?;
        path.pop_if_empty();
        path.extend(segments.iter().copied());
        drop(path);

        Ok(url)
    }

    pub async fn request(
        &self,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<serde_json::Value>,
    ) -> Result<reqwest::Response, CoreError> {
        self.send(
            method,
            url,
            body.map(|value| ("application/json", value.to_string().into_bytes())),
        )
        .await
    }

    pub async fn send(
        &self,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<(&str, Vec<u8>)>,
    ) -> Result<reqwest::Response, CoreError> {
        if url.scheme() != self.base_url.scheme()
            || url.host_str() != self.base_url.host_str()
            || url.port_or_known_default() != self.base_url.port_or_known_default()
        {
            return Err(CoreError::from_message("API URL does not match the configured service"));
        }

        let scopes = self.scope.split(" ").collect::<Vec<_>>();
        let token = self.credential.token(&scopes).await?;
        let mut request = self.client.request(method, url).bearer_auth(token);

        if let Some((content_type, body)) = body {
            request = request.header(reqwest::header::CONTENT_TYPE, content_type).body(body);
        }

        let response = request.send().await.map_err(CoreError::from_error)?;

        if !response.status().is_success() {
            return Err(CoreError::from_message(format!(
                "API request failed with status {}",
                response.status()
            )));
        }

        Ok(response)
    }

    pub async fn json<T: serde::de::DeserializeOwned>(
        &self,
        method: reqwest::Method,
        url: reqwest::Url,
        body: Option<serde_json::Value>,
    ) -> Result<T, CoreError> {
        self.request(method, url, body)
            .await?
            .json()
            .await
            .map_err(CoreError::from_error)
    }

    pub async fn list<T: serde::de::DeserializeOwned>(&self, url: reqwest::Url) -> Result<Vec<T>, CoreError> {
        let mut url = Some(url);
        let mut values = Vec::new();

        while let Some(next) = url {
            let page: ApiPage<T> = self.json(reqwest::Method::GET, next, None).await?;
            values.extend(page.value);
            url = page
                .next_link
                .map(|link| reqwest::Url::parse(&link))
                .transpose()
                .map_err(CoreError::from_error)?;
        }

        Ok(values)
    }
}

#[derive(serde::Deserialize)]
struct ApiPage<T> {
    value: Vec<T>,

    #[serde(rename = "@odata.nextLink")]
    next_link: Option<String>,
}
