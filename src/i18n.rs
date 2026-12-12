use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[derive(Default)]
pub(crate) enum Language {
    #[default]
    En,
    Pt,
}


impl Language {
    pub(crate) fn display_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Pt => "Portugues",
        }
    }
}

/// All user-facing strings, in one place, so every label has both an
/// English and a Portuguese version side by side instead of scattering
/// `match self.language` calls through the UI code.
pub(crate) struct Tr {
    pub(crate) ignore_mouse_hover: &'static str,
    pub(crate) mirror_hover: &'static str,
    pub(crate) history_window_title: &'static str,
    pub(crate) delete: &'static str,
    pub(crate) delete_hover: &'static str,
    pub(crate) drop_hint: &'static str,
    pub(crate) settings: &'static str,
    pub(crate) language: &'static str,
    pub(crate) alt_override_setting: &'static str,
    pub(crate) alt_override_setting_hover: &'static str,
    pub(crate) renderer_label: &'static str,
    pub(crate) renderer_wgpu: &'static str,
    pub(crate) renderer_wgpu_hover: &'static str,
    pub(crate) renderer_glow: &'static str,
    pub(crate) renderer_glow_hover: &'static str,
    pub(crate) renderer_restart_button: &'static str,
    pub(crate) open_original_short: &'static str,
    pub(crate) err_could_not_open: &'static str,
    pub(crate) err_no_clipboard_access: &'static str,
    pub(crate) err_clipboard_not_image: &'static str,
    pub(crate) err_paste_save_failed: &'static str,
    pub(crate) msg_pasted: &'static str,
    pub(crate) err_no_clipboard_image: &'static str,
    /// Tooltip suffix listing a control's keyboard shortcut; `{key}` is
    /// replaced with the chord from the keymap.
    pub(crate) shortcut_hint: &'static str,
    pub(crate) help_title: &'static str,
    pub(crate) help_close_hint: &'static str,
    pub(crate) help_zoom: &'static str,
    pub(crate) help_mouse_wheel: &'static str,
    pub(crate) help_pan: &'static str,
    pub(crate) help_left_drag: &'static str,
    pub(crate) help_move_window: &'static str,
    pub(crate) help_right_drag: &'static str,
    pub(crate) help_interact: &'static str,
    pub(crate) help_hold_alt: &'static str,
    pub(crate) shortcuts_button: &'static str,
    pub(crate) shortcuts_title: &'static str,
    pub(crate) global_tag: &'static str,
    pub(crate) change: &'static str,
    pub(crate) cancel: &'static str,
    pub(crate) swap: &'static str,
    pub(crate) capture_prompt: &'static str,
    pub(crate) key_in_use: &'static str,
    pub(crate) shift_rejected: &'static str,
    pub(crate) global_needs_modifier: &'static str,
    pub(crate) restore_defaults: &'static str,
    pub(crate) err_hotkey_taken: &'static str,
    pub(crate) values_hover: &'static str,
    pub(crate) opacity: &'static str,
    pub(crate) msg_opacity: &'static str,
    pub(crate) msg_grid: &'static str,
    pub(crate) grid_off: &'static str,
    pub(crate) grid_thirds: &'static str,
    pub(crate) grid_4x4: &'static str,
    pub(crate) grid_diagonals: &'static str,
    pub(crate) history_empty: &'static str,
    pub(crate) history_open: &'static str,
    pub(crate) history_remove: &'static str,
}

pub(crate) fn tr(language: Language) -> Tr {
    match language {
        Language::En => Tr {
            ignore_mouse_hover: "While pinned, clicks already pass through automatically except over the image. Use this to force click-through everywhere (even over the image); the same shortcut undoes it. Hold Alt to temporarily interact with everything instead.",
            mirror_hover: "Flip the image horizontally, useful for spotting drawing mistakes.",
            history_window_title: "ExImg - History",
            delete: "\u{2716}",
            delete_hover: "Remove from history (and delete the file, if it's a pasted image)",
            drop_hint: "Drag an image onto this window or paste with Ctrl+V",
            settings: "Settings",
            language: "Language",
            alt_override_setting: "Alt = interact with everything",
            alt_override_setting_hover: "While pinned, holding Alt temporarily makes the whole window interactive, ignoring hover/transparency. Turn off if it gets in the way.",
            renderer_label: "Graphics backend (restart required)",
            renderer_glow: "OpenGL (recommended)",
            renderer_glow_hover: "Confirmed to render the pinned overlay's transparent areas correctly.",
            renderer_wgpu: "DirectX/Vulkan",
            renderer_wgpu_hover: "May use less power, but on some GPUs/drivers the pinned overlay's transparent areas render solid black instead of see-through. Switch back to OpenGL if that happens.",
            renderer_restart_button: "Restart now to apply",
            open_original_short: "Open at original size",
            err_could_not_open: "Failed to open {path}: {err}",
            err_no_clipboard_access: "Could not access the clipboard: {err}",
            err_clipboard_not_image: "Could not read the clipboard image",
            err_paste_save_failed: "Pasted, but failed to save to history: {err}",
            msg_pasted: "Pasted image from clipboard",
            err_no_clipboard_image: "No image on the clipboard ({err})",
            shortcut_hint: "Shortcut: {key}",
            help_title: "Keyboard shortcuts",
            help_close_hint: "Esc, F1 or click to close",
            help_zoom: "Zoom",
            help_mouse_wheel: "Mouse wheel",
            help_pan: "Pan",
            help_left_drag: "Left-drag",
            help_move_window: "Move window",
            help_right_drag: "Right-drag",
            help_interact: "Interact while pinned",
            help_hold_alt: "Hold Alt",
            shortcuts_button: "Shortcuts...",
            shortcuts_title: "Shortcuts",
            global_tag: "global",
            change: "Change",
            cancel: "Cancel",
            swap: "Swap",
            capture_prompt: "Press a key... (Esc cancels)",
            key_in_use: "{key} is already used by \"{action}\".",
            shift_rejected: "Shift combos aren't allowed (they clash with drawing apps). Use a single key, Ctrl+ or Alt+.",
            global_needs_modifier: "The global shortcut needs Ctrl and/or Alt.",
            restore_defaults: "Restore defaults",
            err_hotkey_taken: "Could not register the global shortcut {key}; another app may be using it. Change it in Settings > Shortcuts.",
            values_hover: "Show the image in grayscale to check values (light/dark) without color.",
            opacity: "Image opacity",
            msg_opacity: "Opacity: {pct}%",
            msg_grid: "Grid: {mode}",
            grid_off: "Off",
            grid_thirds: "Thirds",
            grid_4x4: "4x4",
            grid_diagonals: "Diagonals",
            history_empty: "No images yet. Drop or paste one into the main window.",
            history_open: "Open",
            history_remove: "Remove",
        },
        Language::Pt => Tr {
            ignore_mouse_hover: "Fixado, os cliques ja passam direto automaticamente, exceto sobre a imagem. Use isso pra forcar o clique-atraves em qualquer lugar (mesmo sobre a imagem); o mesmo atalho desfaz. Segure Alt pra interagir com tudo temporariamente.",
            mirror_hover: "Inverte a imagem horizontalmente, util pra notar erros de desenho.",
            history_window_title: "ExImg - Historico",
            delete: "\u{2716}",
            delete_hover: "Remover do historico (e apagar o arquivo, se for uma imagem colada)",
            drop_hint: "Arraste uma imagem para esta janela ou cole com Ctrl+V",
            settings: "Configuracoes",
            language: "Idioma",
            alt_override_setting: "Alt = interagir com tudo",
            alt_override_setting_hover: "Fixado, segurar Alt torna a janela toda interativa temporariamente, ignorando hover/transparencia. Desative se incomodar.",
            renderer_label: "Motor grafico (precisa reiniciar)",
            renderer_glow: "OpenGL (recomendado)",
            renderer_glow_hover: "Confirmado que renderiza certo a area transparente do modo fixado.",
            renderer_wgpu: "DirectX/Vulkan",
            renderer_wgpu_hover: "Pode usar menos energia, mas em algumas GPUs/drivers a area transparente do modo fixado fica preta em vez de transparente. Volte pro OpenGL se isso acontecer.",
            renderer_restart_button: "Reiniciar agora pra aplicar",
            open_original_short: "Abrir tamanho original",
            err_could_not_open: "Falha ao abrir {path}: {err}",
            err_no_clipboard_access: "Nao foi possivel acessar o clipboard: {err}",
            err_clipboard_not_image: "Nao foi possivel interpretar a imagem do clipboard",
            err_paste_save_failed: "Imagem colada, mas falhou ao salvar no historico: {err}",
            msg_pasted: "Imagem colada da area de transferencia",
            err_no_clipboard_image: "Sem imagem no clipboard ({err})",
            shortcut_hint: "Atalho: {key}",
            help_title: "Atalhos de teclado",
            help_close_hint: "Esc, F1 ou clique pra fechar",
            help_zoom: "Zoom",
            help_mouse_wheel: "Roda do mouse",
            help_pan: "Mover a imagem",
            help_left_drag: "Arrastar com botao esquerdo",
            help_move_window: "Mover a janela",
            help_right_drag: "Arrastar com botao direito",
            help_interact: "Interagir fixado",
            help_hold_alt: "Segurar Alt",
            shortcuts_button: "Atalhos...",
            shortcuts_title: "Atalhos",
            global_tag: "global",
            change: "Alterar",
            cancel: "Cancelar",
            swap: "Trocar",
            capture_prompt: "Pressione uma tecla... (Esc cancela)",
            key_in_use: "{key} ja esta em uso por \"{action}\".",
            shift_rejected: "Combinacoes com Shift nao sao permitidas (conflitam com apps de desenho). Use uma tecla, Ctrl+ ou Alt+.",
            global_needs_modifier: "O atalho global precisa de Ctrl e/ou Alt.",
            restore_defaults: "Restaurar padroes",
            err_hotkey_taken: "Nao foi possivel registrar o atalho global {key}; outro app pode estar usando. Altere em Configuracoes > Atalhos.",
            values_hover: "Mostra a imagem em tons de cinza pra conferir valores (claro/escuro) sem a cor.",
            opacity: "Opacidade da imagem",
            msg_opacity: "Opacidade: {pct}%",
            msg_grid: "Grade: {mode}",
            grid_off: "Desligada",
            grid_thirds: "Tercos",
            grid_4x4: "4x4",
            grid_diagonals: "Diagonais",
            history_empty: "Nenhuma imagem ainda. Arraste ou cole uma na janela principal.",
            history_open: "Abrir",
            history_remove: "Remover",
        },
    }
}

impl Tr {
    pub(crate) fn grid_mode(&self, mode: crate::persist::settings::GridMode) -> &'static str {
        use crate::persist::settings::GridMode as G;
        match mode {
            G::Off => self.grid_off,
            G::Thirds => self.grid_thirds,
            G::Grid4 => self.grid_4x4,
            G::Diagonals => self.grid_diagonals,
        }
    }
}

/// Display name of a rebindable command (help overlay, shortcut editor).
pub(crate) fn command_name(language: Language, c: crate::input::keymap::Command) -> &'static str {
    use crate::input::keymap::Command as C;
    match language {
        Language::En => match c {
            C::Paste => "Paste image",
            C::Pin => "Pin to top",
            C::History => "History window",
            C::Mirror => "Mirror",
            C::Fit => "Fit to window",
            C::ResetZoom => "Zoom 100%",
            C::ZoomIn => "Zoom in",
            C::ZoomOut => "Zoom out",
            C::PrevHistory => "Previous history image",
            C::NextHistory => "Next history image",
            C::PrevFile => "Previous image in folder",
            C::NextFile => "Next image in folder",
            C::RotateCcw => "Rotate left",
            C::RotateCw => "Rotate right",
            C::Grayscale => "Grayscale (values)",
            C::OpacityUp => "More opaque",
            C::OpacityDown => "More transparent",
            C::Grid => "Composition grid",
            C::ClickThrough => "Force click-through",
            C::Help => "Show shortcuts",
            C::CloseOverlay => "Close overlay",
            C::Quit => "Quit",
        },
        Language::Pt => match c {
            C::Paste => "Colar imagem",
            C::Pin => "Sempre no topo",
            C::History => "Janela de historico",
            C::Mirror => "Espelhar",
            C::Fit => "Ajustar a janela",
            C::ResetZoom => "Zoom 100%",
            C::ZoomIn => "Aumentar zoom",
            C::ZoomOut => "Diminuir zoom",
            C::PrevHistory => "Imagem anterior do historico",
            C::NextHistory => "Proxima imagem do historico",
            C::PrevFile => "Imagem anterior da pasta",
            C::NextFile => "Proxima imagem da pasta",
            C::RotateCcw => "Girar para a esquerda",
            C::RotateCw => "Girar para a direita",
            C::Grayscale => "Tons de cinza (valores)",
            C::OpacityUp => "Mais opaca",
            C::OpacityDown => "Mais transparente",
            C::Grid => "Grade de composicao",
            C::ClickThrough => "Forcar clique-atraves",
            C::Help => "Mostrar atalhos",
            C::CloseOverlay => "Fechar sobreposicao",
            C::Quit => "Sair",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::keymap::Command;

    #[test]
    fn every_command_has_a_name_in_both_languages() {
        for lang in [Language::En, Language::Pt] {
            for c in Command::ALL {
                assert!(!command_name(lang, c).trim().is_empty(), "{c:?} in {lang:?}");
            }
        }
    }
}
