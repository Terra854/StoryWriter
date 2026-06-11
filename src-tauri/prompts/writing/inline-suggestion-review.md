Inline suggestion review is handled by the app after a writing workflow returns a stage_manuscript_text action.

The model must not apply changes directly. It returns the replacement text and the app renders the selected manuscript range as an inline deletion/insertion diff with accept and reject controls.
