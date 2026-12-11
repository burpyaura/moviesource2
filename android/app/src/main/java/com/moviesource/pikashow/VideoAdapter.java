package com.moviesource.pikashow;

import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.TextView;

import androidx.annotation.NonNull;
import androidx.recyclerview.widget.RecyclerView;

import java.util.ArrayList;
import java.util.List;

public final class VideoAdapter extends RecyclerView.Adapter<VideoAdapter.Holder> {

    public interface Listener {
        void onVideoClick(Video video);
    }

    private final List<Video> all = new ArrayList<>();
    private final List<Video> visible = new ArrayList<>();
    private final Listener listener;

    public VideoAdapter(Listener listener) {
        this.listener = listener;
    }

    public void setVideos(List<Video> videos) {
        all.clear();
        all.addAll(videos);
        visible.clear();
        visible.addAll(videos);
        notifyDataSetChanged();
    }

    public int filter(String query) {
        visible.clear();
        for (Video video : all) {
            if (video.matches(query)) {
                visible.add(video);
            }
        }
        notifyDataSetChanged();
        return visible.size();
    }

    @NonNull
    @Override
    public Holder onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
        View view = LayoutInflater.from(parent.getContext())
                .inflate(R.layout.item_video, parent, false);
        return new Holder(view);
    }

    @Override
    public void onBindViewHolder(@NonNull Holder holder, int position) {
        Video video = visible.get(position);
        holder.title.setText(video.title);

        String meta = video.duration;
        if (!video.year.isEmpty()) {
            meta = meta.isEmpty() ? video.year : meta + "  ·  " + video.year;
        }
        holder.meta.setText(meta);

        if (video.description.isEmpty()) {
            holder.description.setVisibility(View.GONE);
        } else {
            holder.description.setVisibility(View.VISIBLE);
            holder.description.setText(video.description);
        }

        holder.itemView.setOnClickListener(view -> {
            int index = holder.getBindingAdapterPosition();
            if (index != RecyclerView.NO_POSITION) {
                listener.onVideoClick(visible.get(index));
            }
        });
    }

    @Override
    public int getItemCount() {
        return visible.size();
    }

    static final class Holder extends RecyclerView.ViewHolder {
        final TextView title;
        final TextView meta;
        final TextView description;

        Holder(@NonNull View itemView) {
            super(itemView);
            title = itemView.findViewById(R.id.item_title);
            meta = itemView.findViewById(R.id.item_meta);
            description = itemView.findViewById(R.id.item_desc);
        }
    }
}