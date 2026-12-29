//! Apps AyBar déclarées chez Discord et Twitch. Ces numéros sont publics : ils ne donnent accès à rien sans l'accord de la personne.
//! Vide : la connexion en un clic n'est pas proposée.

/// https://discord.com/developers/applications : client public, adresse de retour http://localhost, testeurs invités.
pub const DISCORD: &str = "1577397086285070399";
/// https://dev.twitch.tv/console/apps : type de client « Public », adresse de retour http://localhost.
pub const TWITCH: &str = "xng4jnbdvnvc4ugs1yuv81iafvk72w";

/// `AYBAR_IDS` (« discord,twitch ») les remplace pendant les essais.
pub fn ids() -> (String, String) {
    std::env::var("AYBAR_IDS").ok().and_then(|s| s.split_once(',').map(|(a, b)| (a.into(), b.into()))).unwrap_or((DISCORD.into(), TWITCH.into()))
}
