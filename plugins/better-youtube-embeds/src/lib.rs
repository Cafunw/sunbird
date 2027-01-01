//! Blocks ads in YouTube embeds.

#[derive(sunbird_sdk::Settings)]
#[expect(dead_code, reason = "the host reads these switches itself")]
struct Options {
   #[setting(
      key = "block-ads",
      title = "Block ads",
      description = "Plays YouTube embeds without their ads. Reopen the player after changing this. \
                     A video may take a few seconds to start",
      default = true,
      tweak = YoutubeEmbedAds
   )]
   block_ads:   bool,
}

struct BetterYoutubeEmbeds;

#[sunbird_sdk::plugin(
   platform: ["android", "windows-x86_64", "linux-x86_64"],
   settings: Options,
   grants: [],
   description: "Blocks ads in YouTube embeds",
   version: "1.2.0",
   min_sunbird: "2026.12.27.1758",
   author: "Lumince, Velq-crow",
   enabled: false,
)]
impl Plugin for BetterYoutubeEmbeds {}
