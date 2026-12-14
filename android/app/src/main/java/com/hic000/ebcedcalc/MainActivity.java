package com.hic000.ebcedcalc;

import android.app.Activity;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.Gravity;
import android.view.ViewGroup;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.util.List;

/** Ebced calculator: type a word or phrase, see its total and letter breakdown. */
public class MainActivity extends Activity {

    private TextView resultView;
    private TextView detailView;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        int pad = (int) (20 * getResources().getDisplayMetrics().density);
        root.setPadding(pad, pad, pad, pad);
        root.setLayoutParams(new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        TextView title = new TextView(this);
        title.setText("Ebced değeri");
        title.setTextSize(24);
        root.addView(title);

        TextView label = new TextView(this);
        label.setText("Metin");
        root.addView(label);

        EditText input = new EditText(this);
        input.setHint("Örn. Muhammed, Allah, محمد");
        input.setSingleLine(false);
        root.addView(input);

        resultView = new TextView(this);
        resultView.setTextSize(36);
        root.addView(resultView);

        detailView = new TextView(this);
        detailView.setTextSize(16);
        root.addView(detailView);

        input.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {
            }

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                show(s.toString());
            }

            @Override
            public void afterTextChanged(Editable s) {
            }
        });

        setContentView(root);
        show("");
    }

    private void show(String text) {
        List<Ebced.Letter> parts = Ebced.breakdown(text);
        if (parts.isEmpty()) {
            resultView.setText("");
            detailView.setText(text.trim().isEmpty()
                    ? "Arapça veya Türkçe bir metin girin."
                    : "Ebced değeri olan harf yok");
            return;
        }
        long total = 0;
        StringBuilder detail = new StringBuilder("Harf dökümü\n");
        for (Ebced.Letter part : parts) {
            total += part.value;
            detail.append(part.ch).append(" = ").append(part.value).append('\n');
        }
        resultView.setText(String.valueOf(total));
        resultView.setGravity(Gravity.START);
        detailView.setText(detail.toString().trim());
    }
}
