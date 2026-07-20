use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Language {
    En,
    Pt,
}

impl Default for Language {
    fn default() -> Self {
        Language::En
    }
}

impl Language {
    pub(crate) fn display_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Pt => "Portugues",
        }
    }
}

fn language_file(data_dir: &Path) -> PathBuf {
    data_dir.join("language.json")
}

pub(crate) fn load_language(data_dir: &Path) -> Language {
    std::fs::read_to_string(language_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn save_language(data_dir: &Path, language: Language) {
    if let Ok(s) = serde_json::to_string_pretty(&language) {
        let _ = std::fs::write(language_file(data_dir), s);
    }
}

/// All user-facing strings, in one place, so every label has both an
/// English and a Portuguese version side by side instead of scattering
/// `match self.language` calls through the UI code.
pub(crate) struct Tr {
    pub(crate) pin: &'static str,
    pub(crate) paste: &'static str,
    pub(crate) fit: &'static str,
    pub(crate) reset: &'static str,
    pub(crate) history: &'static str,
    pub(crate) ignore_mouse: &'static str,
    pub(crate) ignore_mouse_hover: &'static str,
    pub(crate) mirror: &'static str,
    pub(crate) mirror_hover: &'static str,
    pub(crate) history_window_title: &'static str,
    pub(crate) history_heading: &'static str,
    pub(crate) delete: &'static str,
    pub(crate) delete_hover: &'static str,
    pub(crate) drop_hint: &'static str,
    pub(crate) settings: &'static str,
    pub(crate) language: &'static str,
    pub(crate) open_original_short: &'static str,
    pub(crate) err_could_not_open: &'static str,
    pub(crate) err_no_clipboard_access: &'static str,
    pub(crate) err_clipboard_not_image: &'static str,
    pub(crate) err_paste_save_failed: &'static str,
    pub(crate) msg_pasted: &'static str,
    pub(crate) err_no_clipboard_image: &'static str,
    pub(crate) msg_loaded_current_size: &'static str,
}

pub(crate) fn tr(language: Language) -> Tr {
    match language {
        Language::En => Tr {
            pin: "\u{1F4CC} Pin to top (T)",
            paste: "Paste (Ctrl+V)",
            fit: "Fit (F)",
            reset: "100% (R)",
            history: "History (H)",
            ignore_mouse: "Click-through (Ctrl+Alt+P)",
            ignore_mouse_hover: "Let clicks pass through to whatever is behind this window. Press Ctrl+Alt+P again to get control back (works even without focus).",
            mirror: "Mirror (M)",
            mirror_hover: "Flip the image horizontally, useful for spotting drawing mistakes.",
            history_window_title: "ExImg - History",
            history_heading: "History",
            delete: "\u{1F5D1}",
            delete_hover: "Remove from history (and delete the file, if it's a pasted image)",
            drop_hint: "Drag an image onto this window or paste with Ctrl+V",
            settings: "Settings",
            language: "Language",
            open_original_short: "Open at original size",
            err_could_not_open: "Failed to open {path}: {err}",
            err_no_clipboard_access: "Could not access the clipboard: {err}",
            err_clipboard_not_image: "Could not read the clipboard image",
            err_paste_save_failed: "Pasted, but failed to save to history: {err}",
            msg_pasted: "Pasted image from clipboard",
            err_no_clipboard_image: "No image on the clipboard ({err})",
            msg_loaded_current_size: "Loaded at the window's current size ({w}x{h}).",
        },
        Language::Pt => Tr {
            pin: "\u{1F4CC} Sempre no topo (T)",
            paste: "Colar (Ctrl+V)",
            fit: "Ajustar (F)",
            reset: "100% (R)",
            history: "Historico (H)",
            ignore_mouse: "Ignorar mouse (Ctrl+Alt+P)",
            ignore_mouse_hover: "Deixa os cliques passarem por baixo da imagem, direto pro app atras dela. Use Ctrl+Alt+P de novo pra recuperar o controle (funciona mesmo sem foco na janela).",
            mirror: "Espelhar (M)",
            mirror_hover: "Inverte a imagem horizontalmente, util pra notar erros de desenho.",
            history_window_title: "ExImg - Historico",
            history_heading: "Historico",
            delete: "\u{1F5D1}",
            delete_hover: "Remover do historico (e apagar o arquivo, se for uma imagem colada)",
            drop_hint: "Arraste uma imagem para esta janela ou cole com Ctrl+V",
            settings: "Configuracoes",
            language: "Idioma",
            open_original_short: "Abrir tamanho original",
            err_could_not_open: "Falha ao abrir {path}: {err}",
            err_no_clipboard_access: "Nao foi possivel acessar o clipboard: {err}",
            err_clipboard_not_image: "Nao foi possivel interpretar a imagem do clipboard",
            err_paste_save_failed: "Imagem colada, mas falhou ao salvar no historico: {err}",
            msg_pasted: "Imagem colada da area de transferencia",
            err_no_clipboard_image: "Sem imagem no clipboard ({err})",
            msg_loaded_current_size: "Carregado no tamanho atual da janela ({w}x{h}).",
        },
    }
}
