package com.moviesource.pikashow;

import org.json.JSONObject;

import java.util.Locale;

public final class Video {
    public final String id;
    public final String title;
    public final String description;
    public final String duration;
    public final String year;
    public final String streamUrl;

    public Video(String id, String title, String description, String duration,
                 String year, String streamUrl) {
        this.id = id;
        this.title = title;
        this.description = description;
        this.duration = duration;
        this.year = year;
        this.streamUrl = streamUrl;
    }

    static Video fromJson(JSONObject json) {
        return new Video(
                json.optString("id"),
                json.optString("title"),
                json.optString("description"),
                json.optString("duration"),
                json.optString("year"),
                json.optString("stream_url"));
    }

    boolean matches(String query) {
        if (query == null) {
            return true;
        }
        String needle = query.trim().toLowerCase(Locale.ROOT);
        if (needle.isEmpty()) {
            return true;
        }
        return title.toLowerCase(Locale.ROOT).contains(needle)
                || description.toLowerCase(Locale.ROOT).contains(needle)
                || year.toLowerCase(Locale.ROOT).contains(needle);
    }
}