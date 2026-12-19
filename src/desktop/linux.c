#include "native.h"
#include <gtk/gtk.h>
#include <atspi/atspi.h>
#include <pulse/simple.h>
#include <string.h>

int capture(void *ctx, Sink sink) {
    pa_sample_spec spec = { PA_SAMPLE_S16NE, 16000, 1 };
    int error = 0;
    pa_simple *stream = pa_simple_new(NULL, "Nevisa", PA_STREAM_RECORD, NULL,
        "Dictation", &spec, NULL, NULL, &error);
    if (!stream) return error ? error : -1;
    int16_t block[1600];
    do {
        if (pa_simple_read(stream, block, sizeof block, &error) < 0) break;
    } while (sink(ctx, block, 1600));
    pa_simple_free(stream);
    return error;
}

static GtkWidget *window, *record, *language, *pause_box, *copy_button, *status_label;
static AtspiAccessible *focused, *target;
static gboolean active;

static void focus_event(AtspiEvent *event, void *unused) {
    if (event->detail1) g_set_object(&focused, event->source);
    else if (focused == event->source) g_clear_object(&focused);
    g_boxed_free(ATSPI_TYPE_EVENT, event);
}

bool insert_phrase(const char *text) {
    if (!target || target != focused) return false;
    AtspiStateSet *states = atspi_accessible_get_state_set(target);
    if (!states) return false;
    bool ok = atspi_state_set_contains(states, ATSPI_STATE_FOCUSED) &&
              atspi_state_set_contains(states, ATSPI_STATE_EDITABLE);
    g_object_unref(states);
    if (!ok || atspi_accessible_get_role(target, NULL) == ATSPI_ROLE_PASSWORD_TEXT) return false;
    AtspiText *field = atspi_accessible_get_text_iface(target);
    AtspiEditableText *edit = atspi_accessible_get_editable_text_iface(target);
    ok = false;
    if (field && edit && atspi_text_get_n_selections(field, NULL) == 0) {
        int pos = atspi_text_get_caret_offset(field, NULL);
        if (pos >= 0 && target == focused) {
            ok = atspi_editable_text_insert_text(edit, pos, text, strlen(text), NULL);
            if (ok) atspi_text_set_caret_offset(field, pos + g_utf8_strlen(text, -1), NULL);
        }
    }
    g_clear_object(&field);
    g_clear_object(&edit);
    return ok;
}

void copy_text(const char *text) {
    GtkClipboard *cb = gtk_clipboard_get(GDK_SELECTION_CLIPBOARD);
    gtk_clipboard_set_text(cb,text,-1);
    gtk_clipboard_store(cb);
}

void display(const char *status, bool running, bool stopping, bool copy) {
    active = running;
    gtk_label_set_text(GTK_LABEL(status_label),status);
    gtk_button_set_label(GTK_BUTTON(record),running ? "Stop recording" : "Start recording");
    gtk_widget_set_sensitive(record,!stopping);
    gtk_widget_set_sensitive(language,!running);
    gtk_widget_set_sensitive(pause_box,!running);
    gtk_widget_set_sensitive(copy_button,copy);
    if (!running) g_clear_object(&target);
}

static gboolean poll_ui(gpointer data) { return poll_events(); }
static void toggle(GtkButton *button, gpointer data) {
    if (!active) g_set_object(&target,focused);
    if (toggle_record(gtk_combo_box_get_active(GTK_COMBO_BOX(language)),
                      gtk_combo_box_get_active(GTK_COMBO_BOX(pause_box))))
        g_timeout_add(75,poll_ui,NULL);
}
static void copy_clicked(GtkButton *button, gpointer data) { copy_last(); }
static gboolean closing(GtkWidget *widget, GdkEvent *event, gpointer data) {
    if (active && gtk_widget_get_sensitive(record)) toggle(NULL,NULL);
    return active;
}
static GtkWidget *choices(GtkWidget *box, const char *label, const char **items, int index) {
    GtkWidget *row=gtk_box_new(GTK_ORIENTATION_HORIZONTAL,8);
    gtk_container_add(GTK_CONTAINER(box),row);
    gtk_container_add(GTK_CONTAINER(row),gtk_label_new(label));
    GtkWidget *menu=gtk_combo_box_text_new();
    for (;*items;items++) gtk_combo_box_text_append_text(GTK_COMBO_BOX_TEXT(menu),*items);
    gtk_combo_box_set_active(GTK_COMBO_BOX(menu),index);
    gtk_box_pack_end(GTK_BOX(row),menu,FALSE,FALSE,0);
    return menu;
}

static int command(GApplication *app, GApplicationCommandLine *cmd, gpointer data) {
    if (!window) {
        window=gtk_application_window_new(GTK_APPLICATION(app));
        gtk_window_set_title(GTK_WINDOW(window),"Nevisa");
        gtk_window_set_keep_above(GTK_WINDOW(window),TRUE);
        gtk_window_set_accept_focus(GTK_WINDOW(window),FALSE);
        gtk_window_set_focus_on_map(GTK_WINDOW(window),FALSE);
        gtk_container_set_border_width(GTK_CONTAINER(window),14);
        GtkWidget *box=gtk_box_new(GTK_ORIENTATION_VERTICAL,10);
        gtk_widget_set_size_request(box,300,-1);
        gtk_container_add(GTK_CONTAINER(window),box);
        gtk_container_add(GTK_CONTAINER(box),gtk_label_new("Nevisa ? Offline dictation"));
        record=gtk_button_new();
        gtk_container_add(GTK_CONTAINER(box),record);
        language=choices(box,"Language",(const char *[]){"Auto","English","Persian",NULL},0);
        pause_box=choices(box,"Pause",(const char *[]){"0.5 s","1 s","2 s","3 s",NULL},1);
        copy_button=gtk_button_new_with_label("Copy");
        gtk_container_add(GTK_CONTAINER(box),copy_button);
        status_label=gtk_label_new(NULL);
        gtk_label_set_line_wrap(GTK_LABEL(status_label),TRUE);
        gtk_label_set_max_width_chars(GTK_LABEL(status_label),40);
        gtk_container_add(GTK_CONTAINER(box),status_label);
        g_signal_connect(record,"clicked",G_CALLBACK(toggle),NULL);
        g_signal_connect(copy_button,"clicked",G_CALLBACK(copy_clicked),NULL);
        g_signal_connect(window,"delete-event",G_CALLBACK(closing),NULL);
        atspi_init();
        AtspiEventListener *listener=atspi_event_listener_new(focus_event,NULL,NULL);
        atspi_event_listener_register(listener,"object:state-changed:focused",NULL);
        display("Ready",false,false,false);
        gtk_widget_show_all(window);
    }
    if (g_variant_dict_contains(g_application_command_line_get_options_dict(cmd),"toggle")) toggle(NULL,NULL);
    return 0;
}

int desktop(bool start) {
    g_setenv("GDK_BACKEND","x11",FALSE);
    GtkApplication *app=gtk_application_new("io.github.nevisa.Dictation",G_APPLICATION_HANDLES_COMMAND_LINE);
    g_application_add_main_option(G_APPLICATION(app),"toggle",0,0,G_OPTION_ARG_NONE,"Toggle dictation",NULL);
    g_signal_connect(app,"command-line",G_CALLBACK(command),NULL);
    char *args[]={"Nevisa",start ? "--toggle" : NULL,NULL};
    int code=g_application_run(G_APPLICATION(app),start ? 2 : 1,args);
    g_object_unref(app);
    return code;
}
