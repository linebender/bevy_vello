use crate::{integrations::lottie::LottieAssetVariant, prelude::*};

/// A named Lottie playback state with optional overrides and outgoing transitions.
#[derive(Debug, Clone)]
pub struct PlayerState<A: LottieAssetVariant> {
    /// The name used to register this state with a player and target it from transitions.
    pub id: &'static str,
    /// The animation component to install when entering this state. `None` keeps the current component.
    pub asset: Option<A>,
    /// The theme to install when entering this state. `None` keeps the current theme.
    pub theme: Option<Theme>,
    /// The playback options to install on entry. `None` keeps the current options component.
    pub options: Option<PlaybackOptions>,
    /// The transitions available while this state is active.
    pub transitions: Vec<PlayerTransition>,
    /// Whether leaving this state requests a seek to the first frame in the destination
    /// state's playback direction and segment.
    /// The destination state must specify an asset for the seek to occur.
    pub reset_playhead_on_exit: bool,
    /// Whether entering this state requests a seek to the first frame in its playback
    /// direction and segment.
    /// This state must specify an asset for the seek to occur.
    pub reset_playhead_on_start: bool,
}

impl<A: LottieAssetVariant> PlayerState<A> {
    /// Create a state with the given ID, without overrides, transitions, or playhead resets.
    pub fn new(id: &'static str) -> Self {
        Self {
            id,
            asset: Default::default(),
            options: Default::default(),
            theme: Default::default(),
            transitions: vec![],
            reset_playhead_on_exit: false,
            reset_playhead_on_start: false,
        }
    }

    /// Set the animation component to install when entering this state.
    pub fn asset(mut self, asset: A) -> Self {
        self.asset.replace(asset);
        self
    }

    /// Set the theme to install when entering this state.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme.replace(theme);
        self
    }

    /// Set the playback options to install when entering this state.
    pub fn playback_options(mut self, options: PlaybackOptions) -> Self {
        self.options.replace(options);
        self
    }

    /// Append an outgoing transition to this state.
    pub fn transition(mut self, transition: PlayerTransition) -> Self {
        self.transitions.push(transition);
        self
    }

    /// Request a playhead reset when leaving this state.
    pub fn reset_playhead_on_exit(mut self) -> Self {
        self.reset_playhead_on_exit = true;
        self
    }

    /// Request a playhead reset when entering this state.
    pub fn reset_playhead_on_start(mut self) -> Self {
        self.reset_playhead_on_start = true;
        self
    }

    /// Replace the animation override. Pass `None` to keep the current animation on entry.
    pub fn set_asset(mut self, asset: Option<A>) -> Self {
        self.asset = asset;
        self
    }

    /// Replace the theme override. Pass `None` to keep the current theme on entry.
    pub fn set_theme(mut self, theme: Option<Theme>) -> Self {
        self.theme = theme;
        self
    }

    /// Replace the playback options override. Pass `None` to keep the current options on entry.
    pub fn set_playback_options(mut self, options: Option<PlaybackOptions>) -> Self {
        self.options = options;
        self
    }

    /// Replace all outgoing transitions with the supplied list.
    pub fn set_transitions(mut self, transitions: Vec<PlayerTransition>) -> Self {
        self.transitions = transitions;
        self
    }

    /// Set whether leaving this state requests a playhead reset.
    pub fn set_reset_playhead_on_exit(mut self, reset: bool) -> Self {
        self.reset_playhead_on_exit = reset;
        self
    }

    /// Set whether entering this state requests a playhead reset.
    pub fn set_reset_playhead_on_start(mut self, reset: bool) -> Self {
        self.reset_playhead_on_start = reset;
        self
    }

    /// Borrow the animation override to be installed on entry, if set.
    pub fn get_asset(&self) -> Option<&A> {
        self.asset.as_ref()
    }

    /// Borrow the theme override to be installed on entry, if set.
    pub fn get_theme(&self) -> Option<&Theme> {
        self.theme.as_ref()
    }

    /// Borrow the playback options override to be installed on entry, if set.
    pub fn get_playback_options(&self) -> Option<&PlaybackOptions> {
        self.options.as_ref()
    }

    /// Borrow the list of outgoing transitions in registration order.
    pub fn get_transitions(&self) -> &Vec<PlayerTransition> {
        self.transitions.as_ref()
    }

    /// Return whether leaving this state requests a playhead reset.
    pub fn get_reset_playhead_on_exit(&self) -> bool {
        self.reset_playhead_on_exit
    }

    /// Return whether entering this state requests a playhead reset.
    pub fn get_reset_playhead_on_start(&self) -> bool {
        self.reset_playhead_on_start
    }
}
