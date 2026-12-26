package com.soulforge.fixture;

import java.nio.file.Files;
import com.google.gson.Gson;

public class SampleApp {
    public static void main(String[] args) {
        System.getenv("SOULFORGE_MODE");
        Files.exists(null);
    }

    private native int nativeCheck();
}
