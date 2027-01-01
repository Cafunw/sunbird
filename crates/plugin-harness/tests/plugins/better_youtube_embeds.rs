use phoenix_runtime::Tweak;
use plugin_harness::scenario;

scenario!(blocks_ads_until_switched_off, |app| {
   assert_eq!(app.tweaks(), [Tweak::YoutubeEmbedAds]);
   app.setting("block-ads").switch(false);
   assert!(app.tweaks().is_empty());
   app.setting("block-ads").switch(true);
   assert_eq!(app.tweaks(), [Tweak::YoutubeEmbedAds]);
});
