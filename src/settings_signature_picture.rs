//! Settings › Composing: a picture for the signature (a logo), chosen from the computer.
//!
//! The picture is prepared and kept by the engine (`signature_pictures`: made small, written
//! again without the file's metadata, at most 100 KB) and goes inside every message as an
//! inline part, never as an attachment and never from a server. Here it is picked, shown,
//! placed beside or above the text, sized, and taken out.

use super::*;
use crate::settings::{PicturePlacement, PictureSize, SignaturePicture};
use nimbra_core::signature_pictures::{self, PictureError};

impl SettingsWindow {
    /// The picture's rows under the signature's editor: the picture (Add, Change, Remove),
    /// and once there is one, where it goes and how large it is.
    pub(super) fn signature_picture_rows(
        &mut self,
        t: &Theme,
        signature: &crate::settings::Signature,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let picture = signature.picture.clone();
        let busy = self.sig_picture_busy.as_deref() == Some(signature.id.as_str());
        let note = self
            .sig_picture_note
            .as_ref()
            .filter(|(id, _)| *id == signature.id)
            .map(|(_, note)| note.clone());
        let detail = t!("settings-signature-picture-detail");

        // The picture as it is kept, in a small frame; the image icon when there is none.
        let shown = picture
            .as_ref()
            .and_then(|p| crate::signature_images::image(&signature_pictures::src(&p.id)));
        let thumb = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(40.))
            .p(dp(4.))
            .rounded(dp(8.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .overflow_hidden()
            .child(match shown {
                Some(image) => gpui::img(image)
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element(),
                None => icon("image", 16., t.text3).into_any_element(),
            });

        let id = signature.id.clone();
        let pick_label = if busy {
            t!("settings-signature-picture-adding")
        } else if picture.is_some() {
            t!("settings-signature-picture-change")
        } else {
            t!("settings-signature-picture-add")
        };
        let pick = button(t, ButtonKind::Secondary, &pick_label, None)
            .id("sig-picture-pick")
            .stop(self.stops.get("sig-picture-pick", cx), t)
            .press_soft()
            .when(busy, |d| d.opacity(0.6))
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.sig_picture_busy.is_none() {
                    this.pick_signature_picture(id.clone(), cx);
                }
            }));
        let remove = picture.as_ref().map(|_| {
            let id = signature.id.clone();
            div()
                .id("sig-picture-remove")
                .stop(self.stops.get("sig-picture-remove", cx), t)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(32.))
                .rounded(dp(8.))
                .border_1()
                .border_color(t.border)
                .cursor_pointer()
                .hover({
                    let rose = t.rose;
                    move |s| s.bg(rose.opacity(0.1)).border_color(rose.opacity(0.35))
                })
                .press_soft()
                .tooltip(tip(t.dark, t!("settings-signature-picture-remove"), ""))
                .child(icon("trash", 15., t.rose))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.sig_picture_note = None;
                    this.change_signature(&id, cx, |s| s.picture = None);
                    this.show_signature_picture();
                }))
        });
        let control = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(8.))
            .child(thumb)
            .child(pick)
            .children(remove);
        // Why the last file chosen didn't work, in place of the explanation.
        let mut rows = vec![match note {
            Some(note) => row_with(
                t,
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(2.))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!("settings-signature-picture")),
                    )
                    .child(meta(note, t.rose))
                    .into_any_element(),
                "",
                control,
            ),
            None => row(t, &t!("settings-signature-picture"), &detail, control),
        }];

        let Some(picture) = picture else {
            return rows;
        };
        let places = [
            t!("settings-signature-picture-beside"),
            t!("settings-signature-picture-above"),
        ];
        let id = signature.id.clone();
        let place = self.choice_with(
            t,
            "sig-picture-place",
            &t!("settings-signature-picture-placement"),
            &places.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
            match picture.placement {
                PicturePlacement::Beside => 0,
                PicturePlacement::Above => 1,
            },
            cx,
            move |this, i, cx| {
                let placement = [PicturePlacement::Beside, PicturePlacement::Above][i];
                this.change_picture(&id, cx, |p| p.placement = placement);
            },
        );
        rows.push(row(
            t,
            &t!("settings-signature-picture-placement"),
            "",
            place,
        ));
        let sizes = [
            t!("settings-signature-picture-small"),
            t!("settings-signature-picture-medium"),
            t!("settings-signature-picture-large"),
        ];
        let id = signature.id.clone();
        let size = self.choice_with(
            t,
            "sig-picture-size",
            &t!("settings-signature-picture-size"),
            &sizes.iter().map(|s| s.as_ref()).collect::<Vec<_>>(),
            match picture.size {
                PictureSize::Small => 0,
                PictureSize::Medium => 1,
                PictureSize::Large => 2,
            },
            cx,
            move |this, i, cx| {
                let size = [PictureSize::Small, PictureSize::Medium, PictureSize::Large][i];
                this.change_picture(&id, cx, |p| p.size = size);
            },
        );
        rows.push(row(t, &t!("settings-signature-picture-size"), "", size));
        rows
    }

    /// Changes how the signature's picture is laid out, and shows the result.
    fn change_picture(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut SignaturePicture),
    ) {
        self.change_signature(id, cx, |s| {
            if let Some(picture) = &mut s.picture {
                change(picture);
            }
        });
        self.show_signature_picture();
    }

    /// The Preview, drawn again: the picture is only seen there (the text editor holds the
    /// text alone).
    fn show_signature_picture(&mut self) {
        self.sig_mode = SigMode::Preview;
        self.sig_source = None;
        self.sig_loaded = None;
    }

    /// The system's Open dialog; the file chosen is read and prepared in the background,
    /// then becomes signature `id`'s picture.
    fn pick_signature_picture(&mut self, id: String, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("settings-signature-picture-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            // What it shows, for those who can't see it: the file's name, as words.
            let alt: String = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().replace(['-', '_'], " "))
                .unwrap_or_default()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(60)
                .collect();
            let busy = this.update(cx, |this, cx| {
                this.sig_picture_busy = Some(id.clone());
                this.sig_picture_note = None;
                cx.notify();
            });
            if busy.is_err() {
                return;
            }
            let added = cx
                .background_executor()
                .spawn(async move {
                    use std::io::Read;
                    let mut bytes = Vec::new();
                    // One byte past the limit is enough to know it is over.
                    std::fs::File::open(&path)
                        .and_then(|file| {
                            file.take(signature_pictures::MAX_INPUT as u64 + 1)
                                .read_to_end(&mut bytes)
                        })
                        .map_err(|_| None)?;
                    signature_pictures::add(&bytes).map_err(Some)
                })
                .await;
            this.update(cx, |this, cx| {
                this.sig_picture_busy = None;
                match added {
                    Ok(kept) => {
                        let placement = this
                            .owner
                            .read(cx)
                            .settings
                            .signature(&id)
                            .and_then(|s| s.picture.as_ref())
                            .map(|p| (p.placement, p.size));
                        let (placement, size) = placement.unwrap_or_default();
                        this.change_signature(&id, cx, |s| {
                            s.picture = Some(SignaturePicture {
                                id: kept.id,
                                width: kept.width,
                                height: kept.height,
                                alt,
                                placement,
                                size,
                            });
                        });
                        this.show_signature_picture();
                    }
                    Err(error) => {
                        let note = match error {
                            None => t!("settings-signature-picture-unreadable"),
                            Some(PictureError::TooLarge) => {
                                t!("settings-signature-picture-too-large")
                            }
                            Some(PictureError::NotAPicture) => {
                                t!("settings-signature-picture-not-picture")
                            }
                            Some(PictureError::TooDetailed) => {
                                t!("settings-signature-picture-too-detailed")
                            }
                            Some(PictureError::NotSaved) => {
                                t!("settings-signature-picture-not-saved")
                            }
                        };
                        this.sig_picture_note = Some((id.clone(), note));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
