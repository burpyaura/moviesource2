package com.moviesource.pikashow;

import android.content.Context;
import android.util.Log;

import org.json.JSONArray;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

public final class Catalog {
    private static final String TAG = "Catalog";
    private static final String ASSET = "catalog.json";

    private Catalog() {
    }

    public static List<Video> load(Context context) {
        List<Video> videos = new ArrayList<>();
        try (InputStream input = context.getAssets().open(ASSET)) {
            ByteArrayOutputStream buffer = new ByteArrayOutputStream();
            byte[] chunk = new byte[8192];
            int read;
            while ((read = input.read(chunk)) > 0) {
                buffer.write(chunk, 0, read);
            }
            String json = new String(buffer.toByteArray(), StandardCharsets.UTF_8);
            JSONArray array = new JSONArray(json);
            for (int i = 0; i < array.length(); i++) {
                videos.add(Video.fromJson(array.getJSONObject(i)));
            }
        } catch (Exception error) {
            Log.e(TAG, "Unable to load bundled catalog", error);
            return Collections.emptyList();
        }
        return videos;
    }
}