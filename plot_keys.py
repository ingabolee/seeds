import plotly.graph_objects as go
import os

def main():
    input_file = 'interleaved_keys.txt'
    output_file = 'keys_plot.html'

    if not os.path.exists(input_file):
        print(f"Error: {input_file} not found.")
        return

    # 1. Read keys from file
    keys = []
    with open(input_file, 'r') as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    # Convert to float to avoid 64-bit integer overflow in Plotly's JSON encoder
                    # Python's int() handles arbitrary precision, and float() will convert it to a double
                    keys.append(float(line))
                except ValueError:
                    print(f"Skipping invalid line: {line}")

    if not keys:
        print("No keys found to plot.")
        return

    # 2. Prepare data for plotting
    # Alternating colors: Blue for Generated, Orange for Original
    colors = ['rgb(31, 119, 180)', 'rgb(255, 127, 14)'] * (len(keys) // 2 + 1)
    colors = colors[:len(keys)]

    # Labels for the x-axis
    labels = []
    for i in range(len(keys) // 2):
        labels.append(f"Gen {i+1}")
        labels.append(f"Orig {i+1}")
    if len(keys) % 2 != 0:
        labels.append(f"Gen {len(keys)//2 + 1}")

    # 3. Create the plot
    fig = go.Figure(data=[
        go.Bar(
            x=list(range(len(keys))),
            y=keys,
            marker_color=colors,
            text=[f"Value: {k}" for k in keys],
            hoverinfo='text+x'
        )
    ])

    # 4. Update layout
    fig.update_layout(
        title='Interleaved Keys (Generated vs Original)',
        xaxis=dict(
            title='Key Index',
            tickmode='array',
            tickvals=list(range(0, len(keys), 2)),
            ticktext=[f"Pair {i//2 + 1}" for i in range(0, len(keys), 2)]
        ),
        yaxis=dict(
            title='Value',
        ),
        template='plotly_dark',
        showlegend=False
    )

    # Add legend manually via dummy traces if needed, but alternating colors are clear
    fig.add_trace(go.Bar(x=[None], y=[None], name='Generated', marker_color='rgb(31, 119, 180)'))
    fig.add_trace(go.Bar(x=[None], y=[None], name='Original', marker_color='rgb(255, 127, 14)'))
    fig.update_layout(showlegend=True)

    # 5. Save the plot
    fig.write_html(output_file)
    print(f"Successfully created plot: {output_file}")

if __name__ == "__main__":
    main()
