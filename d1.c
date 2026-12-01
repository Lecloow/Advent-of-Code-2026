#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>

bool isElemInArray(int* array, int elem, int size) {
    for (int i = 0; i < size; i ++) {
        if (array[i] == elem) {
            return true;
        }
    }
    return false;
}

int getMax(int* array) {
    int max = 0;
    int result[] = {-1,-1,-1};
    for (int j = 0; j < 3; j ++) {
        max = 0;
        for (int i = 0; i < 1000; i ++) {
            if (!isElemInArray(result, i, 1000)) {
                if (array[i] > max) {
                    max = array[i];
                    result[j] = i;
                }
            }
        }
    }

    int r = result[0] * result[1] * result[2];
    return r;
}

int getMin(int* array) {
    int min = 1000;
    int result[] = {-1,-1,-1};
    for (int j = 0; j < 3; j ++) {
        min = 1000;
        for (int i = 0; i < 1000; i ++) {
            if (!isElemInArray(result, i, 1000)) {
                if (array[i] != 0 && array[i] < min) {
                    min = array[i];
                    result[j] = i;
                }
            }
        }
    }

    int r = result[0] * result[1] * result[2];
    return r;
}

int main(void) {
    int n;
    int* array = (int*)malloc(1000*sizeof(int));

    while (scanf("%d", &n) == 1) {
        array[n] += 1;
    }

    int max = getMax(array);
    int min = getMin(array);

    printf("The product of the maxima is: %d\n", max);
    printf("The product of the minima is: %d\n", min);

    return 0;
}