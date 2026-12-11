package com.moviesource.pikashow;

import android.content.Intent;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.View;
import android.widget.EditText;

import androidx.appcompat.app.AppCompatActivity;
import androidx.recyclerview.widget.GridLayoutManager;
import androidx.recyclerview.widget.RecyclerView;

import java.util.List;

public class MainActivity extends AppCompatActivity {

    private VideoAdapter adapter;
    private View emptyView;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        emptyView = findViewById(R.id.empty_view);
        RecyclerView list = findViewById(R.id.video_list);
        list.setLayoutManager(new GridLayoutManager(this, 2));
        adapter = new VideoAdapter(this::openPlayer);
        list.setAdapter(adapter);

        List<Video> videos = Catalog.load(this);
        adapter.setVideos(videos);
        emptyView.setVisibility(videos.isEmpty() ? View.VISIBLE : View.GONE);

        EditText search = findViewById(R.id.search_input);
        search.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence text, int start, int count, int after) {
            }

            @Override
            public void onTextChanged(CharSequence text, int start, int before, int count) {
            }

            @Override
            public void afterTextChanged(Editable text) {
                int matches = adapter.filter(text.toString());
                emptyView.setVisibility(matches == 0 ? View.VISIBLE : View.GONE);
            }
        });
    }

    private void openPlayer(Video video) {
        Intent intent = new Intent(this, PlayerActivity.class);
        intent.putExtra(PlayerActivity.EXTRA_TITLE, video.title);
        intent.putExtra(PlayerActivity.EXTRA_URL, video.streamUrl);
        startActivity(intent);
    }
}