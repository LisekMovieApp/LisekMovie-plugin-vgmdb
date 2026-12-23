//! VGMdb (<https://vgmdb.net>) metadata provider extension for LisekMovie —
//! **skeleton for the coming audio libraries**.
//!
//! VGMdb catalogues video game, anime and film soundtracks: albums,
//! artists (composers, performers), labels and the products an album
//! belongs to. VGMdb itself has no official API; the community JSON mirror
//! `https://vgmdb.info` serves the same pages as JSON (`/search/albums?q=`,
//! `/album/{id}`, `/artist/{id}`).
//!
//! Music needs item kinds `lisek-plugin-api` does not have yet (album,
//! artist, track — LisekMovie only knows films and series today). Until
//! the audio phase adds them, this provider is registered (Admin → Plugins
//! lists it, Fix match accepts `vgmdb:` ids) and answers every film or
//! series question with nothing, without any network request.
//!
//! TODO: implement endpoint — with the audio item kinds: album search and
//! lookup (titles, catalog number, release date, cover, tracklist), artist
//! lookup.

#![cfg_attr(
    not(test),
    warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

use async_trait::async_trait;
use lisek_plugin_api::{
    MediaKind, MetadataProvider, MovieQuery, ProviderCandidate, ProviderError, ProviderMatch,
    SeriesQuery,
};

/// The [`MetadataProvider`] for `"vgmdb"`. Films and series are not in
/// VGMdb: every answer is empty.
#[derive(Debug, Default)]
pub struct VgmdbProvider;

impl VgmdbProvider {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl MetadataProvider for VgmdbProvider {
    fn provider_key(&self) -> &'static str {
        "vgmdb"
    }

    async fn find_movie(
        &self,
        _query: &MovieQuery<'_>,
        _lang: &str,
    ) -> Result<Option<ProviderMatch>, ProviderError> {
        Ok(None)
    }

    async fn find_series(
        &self,
        _query: &SeriesQuery<'_>,
        _lang: &str,
    ) -> Result<Option<ProviderMatch>, ProviderError> {
        Ok(None)
    }

    async fn search(
        &self,
        _kind: MediaKind,
        _title: &str,
        _year: Option<i32>,
        _lang: &str,
    ) -> Result<Vec<ProviderCandidate>, ProviderError> {
        tracing::debug!(
            provider = "vgmdb",
            "music search arrives with audio libraries"
        );
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn films_and_series_get_no_answer() {
        let provider = VgmdbProvider::new();
        assert_eq!(provider.provider_key(), "vgmdb");
        assert!(
            provider
                .search(MediaKind::Movie, "Final Fantasy", None, "en")
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            provider
                .find_movie(
                    &MovieQuery {
                        title: "x",
                        year: None
                    },
                    "en"
                )
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            provider
                .lookup(MediaKind::Series, "1", "en")
                .await
                .unwrap()
                .is_none()
        );
    }
}
